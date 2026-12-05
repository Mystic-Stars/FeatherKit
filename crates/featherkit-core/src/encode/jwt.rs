//! JWT decoding, standard claim interpretation, HS256/384/512 verification, and encoding.

use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use hmac::{Hmac, KeyInit, Mac};
use jiff::Timestamp;
use serde_json::Value;
use sha2::{Sha256, Sha384, Sha512};

use crate::encode::jwt_asymmetric::{AsymmetricAlg, verify_asymmetric};
use crate::format::json::{JsonIndent, parse_json, serialize_value};
use crate::{CoreError, CoreResult};

/// Supported symmetric HMAC algorithms for JWT signing and verification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum JwtAlg {
    #[default]
    Hs256,
    Hs384,
    Hs512,
}

impl JwtAlg {
    /// Returns the JWT `alg` header string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hs256 => "HS256",
            Self::Hs384 => "HS384",
            Self::Hs512 => "HS512",
        }
    }

    /// Parses an `alg` string into a supported HMAC algorithm.
    pub fn parse(alg: &str) -> Option<Self> {
        match alg {
            "HS256" => Some(Self::Hs256),
            "HS384" => Some(Self::Hs384),
            "HS512" => Some(Self::Hs512),
            _ => None,
        }
    }
}

/// Time validity status derived from `exp` and `nbf` claims.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenTimeStatus {
    Active,
    Expired,
    NotYetValid,
    Unknown,
}

/// Signature verification outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyStatus {
    Unverified,
    Valid,
    Invalid,
    UnsupportedAlgorithm,
}

/// One decoded standard claim row for display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JwtClaim {
    pub name: String,
    pub raw_value: String,
    pub interpretation: String,
}

/// Full decoded JWT inspection output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedJwt {
    pub algorithm: String,
    pub key_id: Option<String>,
    pub header_json: String,
    pub payload_json: String,
    pub signing_input: String,
    pub signature_b64: String,
    pub claims: Vec<JwtClaim>,
    pub time_status: TokenTimeStatus,
}

impl DecodedJwt {
    /// Returns `true` when the header algorithm uses asymmetric public-key verification (RS/ES).
    pub fn is_asymmetric(&self) -> bool {
        AsymmetricAlg::parse(&self.algorithm).is_some()
    }

    /// Returns `true` when FeatherKit supports verifying this JWT algorithm.
    pub fn is_supported_verify_alg(&self) -> bool {
        JwtAlg::parse(&self.algorithm).is_some() || self.is_asymmetric()
    }
}

/// Decodes a JWT token without verifying its signature.
pub fn decode_jwt(token: &str) -> CoreResult<DecodedJwt> {
    let trimmed = token.trim();
    let trimmed = trimmed
        .strip_prefix("Bearer ")
        .or_else(|| trimmed.strip_prefix("bearer "))
        .unwrap_or(trimmed)
        .trim();

    let parts: Vec<&str> = trimmed.split('.').collect();
    if parts.len() != 3 {
        return Err(CoreError::invalid_input(
            "JWT must have exactly 3 dot-separated parts (header.payload.signature)",
        ));
    }

    let header_bytes = decode_b64url(parts[0])
        .map_err(|e| CoreError::invalid_input(format!("Invalid JWT header Base64URL: {e}")))?;
    let payload_bytes = decode_b64url(parts[1])
        .map_err(|e| CoreError::invalid_input(format!("Invalid JWT payload Base64URL: {e}")))?;

    let header_str = String::from_utf8(header_bytes)
        .map_err(|_| CoreError::invalid_input("JWT header is not valid UTF-8"))?;
    let payload_str = String::from_utf8(payload_bytes)
        .map_err(|_| CoreError::invalid_input("JWT payload is not valid UTF-8"))?;

    let header_val = parse_json(&header_str)?;
    let payload_val = parse_json(&payload_str)?;

    let algorithm = header_val
        .get("alg")
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_owned();
    let key_id = header_val
        .get("kid")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);

    let header_json = serialize_value(&header_val, JsonIndent::TwoSpaces)?;
    let payload_json = serialize_value(&payload_val, JsonIndent::TwoSpaces)?;

    let now_sec = Timestamp::now().as_second();
    let (claims, time_status) = extract_claims(&payload_val, now_sec);

    Ok(DecodedJwt {
        algorithm,
        key_id,
        header_json,
        payload_json,
        signing_input: format!("{}.{}", parts[0], parts[1]),
        signature_b64: parts[2].to_owned(),
        claims,
        time_status,
    })
}

/// Verifies a decoded JWT against `secret_or_pubkey`:
/// - For `HS256`/`HS384`/`HS512`: raw UTF-8 secret or Base64 secret when `secret_is_base64`.
/// - For `RS256`/`RS384`/`RS512`/`ES256`/`ES384`: SPKI PEM, RSA PKCS#1 PEM, X.509 PEM, JWK, or JWKS.
pub fn verify_jwt(
    decoded: &DecodedJwt,
    secret_or_pubkey: &str,
    secret_is_base64: bool,
) -> VerifyStatus {
    if let Some(asym) = AsymmetricAlg::parse(&decoded.algorithm) {
        if secret_or_pubkey.trim().is_empty() {
            return VerifyStatus::Unverified;
        }
        let Ok(sig_bytes) = decode_b64url(&decoded.signature_b64) else {
            return VerifyStatus::Invalid;
        };
        return if verify_asymmetric(
            asym,
            secret_or_pubkey,
            decoded.key_id.as_deref(),
            decoded.signing_input.as_bytes(),
            &sig_bytes,
        ) {
            VerifyStatus::Valid
        } else {
            VerifyStatus::Invalid
        };
    }

    let Some(alg) = JwtAlg::parse(&decoded.algorithm) else {
        return VerifyStatus::UnsupportedAlgorithm;
    };
    if secret_or_pubkey.is_empty() {
        return VerifyStatus::Unverified;
    }
    let Ok(key_bytes) = resolve_secret(secret_or_pubkey, secret_is_base64) else {
        return VerifyStatus::Invalid;
    };
    let Ok(expected_sig) = decode_b64url(&decoded.signature_b64) else {
        return VerifyStatus::Invalid;
    };
    let computed = compute_hmac(alg, &key_bytes, decoded.signing_input.as_bytes());
    if constant_time_eq(&computed, &expected_sig) {
        VerifyStatus::Valid
    } else {
        VerifyStatus::Invalid
    }
}

/// Encodes and signs a new JWT token using HS256 / HS384 / HS512.
pub fn encode_jwt(
    header_json: &str,
    payload_json: &str,
    alg: JwtAlg,
    secret: &str,
    secret_is_base64: bool,
) -> CoreResult<String> {
    let mut header_val = if header_json.trim().is_empty() {
        serde_json::json!({ "alg": alg.as_str(), "typ": "JWT" })
    } else {
        parse_json(header_json)?
    };
    if let Some(obj) = header_val.as_object_mut() {
        obj.insert("alg".to_owned(), Value::String(alg.as_str().to_owned()));
        obj.entry("typ".to_owned())
            .or_insert_with(|| Value::String("JWT".to_owned()));
    } else {
        return Err(CoreError::invalid_input("JWT header must be a JSON object"));
    }

    let payload_val = if payload_json.trim().is_empty() {
        serde_json::json!({})
    } else {
        parse_json(payload_json)?
    };

    let h_min = serialize_value(&header_val, JsonIndent::Minify)?;
    let p_min = serialize_value(&payload_val, JsonIndent::Minify)?;
    let h_b64 = URL_SAFE_NO_PAD.encode(h_min.as_bytes());
    let p_b64 = URL_SAFE_NO_PAD.encode(p_min.as_bytes());
    let signing_input = format!("{h_b64}.{p_b64}");

    let key_bytes = resolve_secret(secret, secret_is_base64)?;
    let sig = compute_hmac(alg, &key_bytes, signing_input.as_bytes());
    let sig_b64 = URL_SAFE_NO_PAD.encode(sig);

    Ok(format!("{signing_input}.{sig_b64}"))
}

fn resolve_secret(secret: &str, is_base64: bool) -> CoreResult<Vec<u8>> {
    if !is_base64 {
        return Ok(secret.as_bytes().to_vec());
    }
    let cleaned: String = secret
        .chars()
        .filter(|c| !c.is_ascii_whitespace())
        .collect();
    STANDARD
        .decode(&cleaned)
        .or_else(|_| URL_SAFE_NO_PAD.decode(&cleaned))
        .map_err(|e| CoreError::invalid_input(format!("Invalid Base64 secret: {e}")))
}

fn decode_b64url(segment: &str) -> Result<Vec<u8>, base64::DecodeError> {
    let trimmed = segment.trim_end_matches('=');
    URL_SAFE_NO_PAD.decode(trimmed)
}

fn compute_hmac(alg: JwtAlg, key: &[u8], data: &[u8]) -> Vec<u8> {
    match alg {
        JwtAlg::Hs256 => {
            let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts any key size");
            mac.update(data);
            mac.finalize().into_bytes().to_vec()
        }
        JwtAlg::Hs384 => {
            let mut mac = Hmac::<Sha384>::new_from_slice(key).expect("HMAC accepts any key size");
            mac.update(data);
            mac.finalize().into_bytes().to_vec()
        }
        JwtAlg::Hs512 => {
            let mut mac = Hmac::<Sha512>::new_from_slice(key).expect("HMAC accepts any key size");
            mac.update(data);
            mac.finalize().into_bytes().to_vec()
        }
    }
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn extract_claims(payload: &Value, now_sec: i64) -> (Vec<JwtClaim>, TokenTimeStatus) {
    let mut claims = Vec::new();
    let Some(obj) = payload.as_object() else {
        return (claims, TokenTimeStatus::Unknown);
    };

    let standard = [
        ("iss", "Issuer"),
        ("sub", "Subject"),
        ("aud", "Audience"),
        ("jti", "JWT ID"),
        ("iat", "Issued At"),
        ("nbf", "Not Before"),
        ("exp", "Expiration Time"),
    ];

    let mut exp_val: Option<i64> = None;
    let mut nbf_val: Option<i64> = None;

    for (key, desc) in standard {
        let Some(val) = obj.get(key) else {
            continue;
        };
        let raw_value = match val {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        let interpretation = if matches!(key, "iat" | "nbf" | "exp") {
            if let Some(sec) = val.as_i64() {
                if key == "exp" {
                    exp_val = Some(sec);
                }
                if key == "nbf" {
                    nbf_val = Some(sec);
                }
                Timestamp::from_second(sec)
                    .map(|ts| format!("{desc} · {ts}"))
                    .unwrap_or_else(|_| desc.to_owned())
            } else {
                desc.to_owned()
            }
        } else {
            desc.to_owned()
        };
        claims.push(JwtClaim {
            name: key.to_owned(),
            raw_value,
            interpretation,
        });
    }

    let status = if let Some(exp) = exp_val
        && now_sec > exp
    {
        TokenTimeStatus::Expired
    } else if let Some(nbf) = nbf_val
        && now_sec < nbf
    {
        TokenTimeStatus::NotYetValid
    } else if exp_val.is_some() || nbf_val.is_some() {
        TokenTimeStatus::Active
    } else {
        TokenTimeStatus::Unknown
    };

    (claims, status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_decode_and_verify_hs256() {
        let token = encode_jwt(
            r#"{"typ":"JWT"}"#,
            r#"{"sub":"1234567890","name":"Ada","iat":1516239022,"exp":4102444800}"#,
            JwtAlg::Hs256,
            "my-secret-key",
            false,
        )
        .unwrap();

        let decoded = decode_jwt(&format!("Bearer {token}")).unwrap();
        assert_eq!(decoded.algorithm, "HS256");
        assert_eq!(decoded.time_status, TokenTimeStatus::Active);
        assert_eq!(
            verify_jwt(&decoded, "my-secret-key", false),
            VerifyStatus::Valid
        );
        assert_eq!(
            verify_jwt(&decoded, "wrong-secret", false),
            VerifyStatus::Invalid
        );
        assert_eq!(verify_jwt(&decoded, "", false), VerifyStatus::Unverified);
    }

    #[test]
    fn detects_expired_es256_and_unsupported_alg() {
        let h = URL_SAFE_NO_PAD.encode(r#"{"alg":"PS256","typ":"JWT"}"#);
        let p = URL_SAFE_NO_PAD.encode(r#"{"exp":1000}"#);
        let decoded = decode_jwt(&format!("{h}.{p}.sig")).unwrap();
        assert_eq!(decoded.time_status, TokenTimeStatus::Expired);
        assert_eq!(
            verify_jwt(&decoded, "secret", false),
            VerifyStatus::UnsupportedAlgorithm
        );

        // RFC 7515 A.3 ES256 end-to-end verification through decode_jwt + verify_jwt
        let es256_token = "eyJhbGciOiJFUzI1NiJ9.eyJpc3MiOiJqb2UiLA0KICJleHAiOjEzMDA4MTkzODAsDQogImh0dHA6Ly9leGFtcGxlLmNvbS9pc19yb290Ijp0cnVlfQ.DtEhU3ljbEg8L38VWAfUAqOyKAM6-Xx-F4GawxaepmXFCgfTjDxw5djxLa8ISlSApmWQxfKTUJqPP3-Kg6NU1Q";
        let jwk = r#"{"kty":"EC","crv":"P-256","x":"f83OJ3D2xF1Bg8vub9tLe1gHMzV76e8Tus9uPHvRVEU","y":"x_FEzRu9m36HLN_tue659LNpXW6pCyStikYjKIWI5a0"}"#;
        let dec = decode_jwt(es256_token).unwrap();
        assert!(dec.is_asymmetric());
        assert_eq!(verify_jwt(&dec, "", false), VerifyStatus::Unverified);
        assert_eq!(verify_jwt(&dec, jwk, false), VerifyStatus::Valid);
    }
}
