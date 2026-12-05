//! Pure-Rust RS256/384/512 and ES256/384 JWT public-key signature verification.
//!
//! Supports SPKI PEM (`BEGIN PUBLIC KEY`), PKCS#1 PEM (`BEGIN RSA PUBLIC KEY`),
//! X.509 certificate PEM (`BEGIN CERTIFICATE`), single JWK JSON, and JWKS (`{"keys":[...]}`).

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use num_bigint::BigUint;
use num_traits::{One, Zero};
use serde_json::Value;
use sha2::{Digest as _, Sha256, Sha384, Sha512};

use crate::encode::asn1::{DerReader, TAG_OID, parse_pem_blocks};
use crate::encode::x509::parse_pem_certificates;

/// Supported asymmetric JWT verification algorithms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsymmetricAlg {
    Rs256,
    Rs384,
    Rs512,
    Es256,
    Es384,
}

impl AsymmetricAlg {
    pub fn parse(alg: &str) -> Option<Self> {
        match alg {
            "RS256" => Some(Self::Rs256),
            "RS384" => Some(Self::Rs384),
            "RS512" => Some(Self::Rs512),
            "ES256" => Some(Self::Es256),
            "ES384" => Some(Self::Es384),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
enum PublicKey {
    Rsa {
        n: BigUint,
        e: BigUint,
        mod_len: usize,
    },
    Ec {
        curve: EcCurve,
        x: BigUint,
        y: BigUint,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EcCurve {
    P256,
    P384,
}

/// Verifies an asymmetric JWT signature using PEM, X.509 certificate, JWK, or JWKS input.
pub fn verify_asymmetric(
    alg: AsymmetricAlg,
    key_input: &str,
    kid: Option<&str>,
    signing_input: &[u8],
    signature: &[u8],
) -> bool {
    let keys = parse_public_keys(key_input, kid);
    keys.iter()
        .any(|key| verify_with_key(alg, key, signing_input, signature))
}

fn verify_with_key(
    alg: AsymmetricAlg,
    key: &PublicKey,
    signing_input: &[u8],
    signature: &[u8],
) -> bool {
    match (alg, key) {
        (
            AsymmetricAlg::Rs256 | AsymmetricAlg::Rs384 | AsymmetricAlg::Rs512,
            PublicKey::Rsa { n, e, mod_len },
        ) => verify_rsa_pkcs1(alg, n, e, *mod_len, signing_input, signature),
        (
            AsymmetricAlg::Es256,
            PublicKey::Ec {
                curve: EcCurve::P256,
                x,
                y,
            },
        ) => verify_ecdsa(EcCurve::P256, x, y, signing_input, signature),
        (
            AsymmetricAlg::Es384,
            PublicKey::Ec {
                curve: EcCurve::P384,
                x,
                y,
            },
        ) => verify_ecdsa(EcCurve::P384, x, y, signing_input, signature),
        _ => false,
    }
}

fn parse_public_keys(input: &str, kid: Option<&str>) -> Vec<PublicKey> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    // 1. JSON JWK or JWKS
    if trimmed.starts_with('{')
        && let Ok(val) = serde_json::from_str::<Value>(trimmed)
    {
        if let Some(arr) = val.get("keys").and_then(Value::as_array) {
            let mut matched = Vec::new();
            let mut rest = Vec::new();
            for item in arr {
                if let Some(k) = parse_jwk(item) {
                    let is_kid = kid.is_some() && item.get("kid").and_then(Value::as_str) == kid;
                    if is_kid {
                        matched.push(k);
                    } else {
                        rest.push(k);
                    }
                }
            }
            matched.extend(rest);
            return matched;
        }
        if let Some(k) = parse_jwk(&val) {
            return vec![k];
        }
    }

    // 2. X.509 PEM certificate(s) -> extract SPKI
    if trimmed.contains("BEGIN CERTIFICATE")
        && let Ok(certs) = parse_pem_certificates(trimmed)
    {
        let mut out = Vec::new();
        for cert in certs {
            if let Some(k) = parse_spki_der(&cert.spki_der) {
                out.push(k);
            }
        }
        if !out.is_empty() {
            return out;
        }
    }

    // 3. PEM Public Key (SPKI or PKCS#1 RSA)
    if let Ok(blocks) = parse_pem_blocks(trimmed) {
        let mut out = Vec::new();
        for block in blocks {
            match block.label.as_str() {
                "PUBLIC KEY" => {
                    if let Some(k) = parse_spki_der(&block.der) {
                        out.push(k);
                    }
                }
                "RSA PUBLIC KEY" => {
                    if let Some(k) = parse_rsa_pkcs1_der(&block.der) {
                        out.push(k);
                    }
                }
                _ => {}
            }
        }
        return out;
    }

    Vec::new()
}

fn parse_jwk(val: &Value) -> Option<PublicKey> {
    let kty = val.get("kty")?.as_str()?;
    match kty {
        "RSA" => {
            let n_bytes = decode_b64url(val.get("n")?.as_str()?)?;
            let e_bytes = decode_b64url(val.get("e")?.as_str()?)?;
            let n = BigUint::from_bytes_be(&n_bytes);
            let e = BigUint::from_bytes_be(&e_bytes);
            if n.is_zero() || e.is_zero() {
                return None;
            }
            let mod_len = n.bits().div_ceil(8) as usize;
            Some(PublicKey::Rsa { n, e, mod_len })
        }
        "EC" => {
            let curve = match val.get("crv")?.as_str()? {
                "P-256" => EcCurve::P256,
                "P-384" => EcCurve::P384,
                _ => return None,
            };
            let x_bytes = decode_b64url(val.get("x")?.as_str()?)?;
            let y_bytes = decode_b64url(val.get("y")?.as_str()?)?;
            Some(PublicKey::Ec {
                curve,
                x: BigUint::from_bytes_be(&x_bytes),
                y: BigUint::from_bytes_be(&y_bytes),
            })
        }
        _ => None,
    }
}

fn parse_spki_der(der: &[u8]) -> Option<PublicKey> {
    let mut top = DerReader::new(der);
    let mut spki = top.read_sequence().ok()?;
    let mut alg_seq = spki.read_sequence().ok()?;
    let alg_oid = alg_seq.read_oid().ok()?;
    let param_oid = if alg_seq.peek_tag() == Some(TAG_OID) {
        alg_seq.read_oid().ok()
    } else {
        None
    };
    let bits = spki.read_bit_string_bytes().ok()?;

    match alg_oid.as_str() {
        "1.2.840.113549.1.1.1" => parse_rsa_pkcs1_der(bits),
        "1.2.840.10045.2.1" => {
            let curve = match param_oid.as_deref()? {
                "1.2.840.10045.3.1.7" => EcCurve::P256,
                "1.3.132.0.34" => EcCurve::P384,
                _ => return None,
            };
            let coord_len = curve.coord_len();
            // Uncompressed point: 0x04 || x || y
            if bits.len() != 1 + 2 * coord_len || bits[0] != 0x04 {
                return None;
            }
            let x = BigUint::from_bytes_be(&bits[1..1 + coord_len]);
            let y = BigUint::from_bytes_be(&bits[1 + coord_len..]);
            Some(PublicKey::Ec { curve, x, y })
        }
        _ => None,
    }
}

fn parse_rsa_pkcs1_der(der: &[u8]) -> Option<PublicKey> {
    let mut top = DerReader::new(der);
    let mut seq = top.read_sequence().ok()?;
    let n_bytes = seq.read_uint_bytes().ok()?;
    let e_bytes = seq.read_uint_bytes().ok()?;
    let n = BigUint::from_bytes_be(n_bytes);
    let e = BigUint::from_bytes_be(e_bytes);
    if n.is_zero() || e.is_zero() {
        return None;
    }
    let mod_len = n.bits().div_ceil(8) as usize;
    Some(PublicKey::Rsa { n, e, mod_len })
}

fn decode_b64url(s: &str) -> Option<Vec<u8>> {
    URL_SAFE_NO_PAD.decode(s.trim().trim_end_matches('=')).ok()
}

/// RFC 8017 §8.2.2 RSASSA-PKCS1-v1_5 verification.
fn verify_rsa_pkcs1(
    alg: AsymmetricAlg,
    n: &BigUint,
    e: &BigUint,
    k: usize,
    signing_input: &[u8],
    signature: &[u8],
) -> bool {
    if signature.len() != k || k < 64 {
        return false;
    }
    let s = BigUint::from_bytes_be(signature);
    if &s >= n {
        return false;
    }
    let m = s.modpow(e, n);
    let raw = m.to_bytes_be();
    if raw.len() > k {
        return false;
    }
    let mut em = vec![0u8; k];
    em[k - raw.len()..].copy_from_slice(&raw);

    // DER DigestInfo prefixes per RFC 8017 §9.2
    let (prefix, digest): (&[u8], Vec<u8>) = match alg {
        AsymmetricAlg::Rs256 => (
            &[
                0x30, 0x31, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02,
                0x01, 0x05, 0x00, 0x04, 0x20,
            ],
            Sha256::digest(signing_input).to_vec(),
        ),
        AsymmetricAlg::Rs384 => (
            &[
                0x30, 0x41, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02,
                0x02, 0x05, 0x00, 0x04, 0x30,
            ],
            Sha384::digest(signing_input).to_vec(),
        ),
        AsymmetricAlg::Rs512 => (
            &[
                0x30, 0x51, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02,
                0x03, 0x05, 0x00, 0x04, 0x40,
            ],
            Sha512::digest(signing_input).to_vec(),
        ),
        _ => return false,
    };

    let t_len = prefix.len() + digest.len();
    if k < t_len + 11 {
        return false;
    }
    let ps_len = k - t_len - 3;
    if em[0] != 0x00 || em[1] != 0x01 || em[2 + ps_len] != 0x00 {
        return false;
    }
    if !em[2..2 + ps_len].iter().all(|&b| b == 0xFF) {
        return false;
    }
    let tail = &em[3 + ps_len..];
    tail[..prefix.len()] == *prefix && tail[prefix.len()..] == *digest
}

struct CurveParams {
    p: BigUint,
    b: BigUint,
    n: BigUint,
    gx: BigUint,
    gy: BigUint,
}

impl EcCurve {
    const fn coord_len(self) -> usize {
        match self {
            Self::P256 => 32,
            Self::P384 => 48,
        }
    }

    fn params(self) -> CurveParams {
        let hex = |s: &str| BigUint::parse_bytes(s.as_bytes(), 16).expect("valid curve hex");
        match self {
            Self::P256 => CurveParams {
                p: hex("FFFFFFFF00000001000000000000000000000000FFFFFFFFFFFFFFFFFFFFFFFF"),
                b: hex("5AC635D8AA3A93E7B3EBBD55769886BC651D06B0CC53B0F63BCE3C3E27D2604B"),
                n: hex("FFFFFFFF00000000FFFFFFFFFFFFFFFFBCE6FAADA7179E84F3B9CAC2FC632551"),
                gx: hex("6B17D1F2E12C4247F8BCE6E563A440F277037D812DEB33A0F4A13945D898C296"),
                gy: hex("4FE342E2FE1A7F9B8EE7EB4A7C0F9E162BCE33576B315ECECBB6406837BF51F5"),
            },
            Self::P384 => CurveParams {
                p: hex(
                    "FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEFFFFFFFF0000000000000000FFFFFFFF",
                ),
                b: hex(
                    "B3312FA7E23EE7E4988E056BE3F82D19181D9C6EFE8141120314088F5013875AC656398D8A2ED19D2A85C8EDD3EC2AEF",
                ),
                n: hex(
                    "FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFC7634D81F4372DDF581A0DB248B0A77AECEC196ACCC52973",
                ),
                gx: hex(
                    "AA87CA22BE8B05378EB1C71EF320AD746E1D3B628BA79B9859F741E082542A385502F25DBF55296C3A545E3872760AB7",
                ),
                gy: hex(
                    "3617DE4A96262C6F5D9E98BF9292DC29F8F41DBD289A147CE9DA3113B5F0B8C00A60B1CE1D7E819D7A431D7C90EA0E5F",
                ),
            },
        }
    }
}

/// Verifies JWS ES256/ES384 (raw `r || s`) against uncompressed affine public key `(qx, qy)`.
fn verify_ecdsa(
    curve: EcCurve,
    qx: &BigUint,
    qy: &BigUint,
    signing_input: &[u8],
    signature: &[u8],
) -> bool {
    let coord_len = curve.coord_len();
    if signature.len() != coord_len * 2 {
        return false;
    }
    let c = curve.params();
    if qx >= &c.p || qy >= &c.p {
        return false;
    }
    // Check Q lies on y^2 = x^3 - 3x + b (mod p)
    let lhs = mod_mul(qy, qy, &c.p);
    let x3 = mod_mul(&mod_mul(qx, qx, &c.p), qx, &c.p);
    let three_x = mod_mul(&BigUint::from(3u32), qx, &c.p);
    let rhs = mod_add(&mod_sub(&x3, &three_x, &c.p), &c.b, &c.p);
    if lhs != rhs {
        return false;
    }

    let r = BigUint::from_bytes_be(&signature[..coord_len]);
    let s = BigUint::from_bytes_be(&signature[coord_len..]);
    if r.is_zero() || r >= c.n || s.is_zero() || s >= c.n {
        return false;
    }

    let digest = match curve {
        EcCurve::P256 => Sha256::digest(signing_input).to_vec(),
        EcCurve::P384 => Sha384::digest(signing_input).to_vec(),
    };
    let z = BigUint::from_bytes_be(&digest);

    // Since curve order n is prime, s^-1 mod n = s^(n - 2) mod n.
    let exp = &c.n - BigUint::from(2u32);
    let w = s.modpow(&exp, &c.n);
    let u1 = (&z * &w) % &c.n;
    let u2 = (&r * &w) % &c.n;

    let g = (c.gx.clone(), c.gy.clone());
    let q = (qx.clone(), qy.clone());
    let p1 = ec_mul(&u1, &g, &c.p);
    let p2 = ec_mul(&u2, &q, &c.p);
    let Some((rx, _)) = ec_add(p1, p2, &c.p) else {
        return false;
    };
    (rx % &c.n) == r
}

fn mod_add(a: &BigUint, b: &BigUint, p: &BigUint) -> BigUint {
    let s = a + b;
    if &s >= p { s - p } else { s }
}

fn mod_sub(a: &BigUint, b: &BigUint, p: &BigUint) -> BigUint {
    if a >= b { a - b } else { p + a - b }
}

fn mod_mul(a: &BigUint, b: &BigUint, p: &BigUint) -> BigUint {
    (a * b) % p
}

fn mod_inv(a: &BigUint, p: &BigUint) -> BigUint {
    let exp = p - BigUint::from(2u32);
    a.modpow(&exp, p)
}

type AffinePoint = Option<(BigUint, BigUint)>;

fn ec_double(pt: &(BigUint, BigUint), p: &BigUint) -> AffinePoint {
    let (x, y) = pt;
    if y.is_zero() {
        return None;
    }
    let three = BigUint::from(3u32);
    let two = BigUint::from(2u32);
    // lambda = (3*x^2 - 3) / (2*y) mod p (since a = -3 for P-256 and P-384)
    let x2 = mod_mul(x, x, p);
    let num = mod_sub(&mod_mul(&three, &x2, p), &three, p);
    let den = mod_mul(&two, y, p);
    let lam = mod_mul(&num, &mod_inv(&den, p), p);
    let x3 = mod_sub(&mod_sub(&mod_mul(&lam, &lam, p), x, p), x, p);
    let y3 = mod_sub(&mod_mul(&lam, &mod_sub(x, &x3, p), p), y, p);
    Some((x3, y3))
}

fn ec_add(a: AffinePoint, b: AffinePoint, p: &BigUint) -> AffinePoint {
    let ((x1, y1), (x2, y2)) = match (a, b) {
        (Some(p1), Some(p2)) => (p1, p2),
        (Some(p1), None) => return Some(p1),
        (None, Some(p2)) => return Some(p2),
        (None, None) => return None,
    };
    if x1 == x2 {
        if y1 == y2 {
            return ec_double(&(x1, y1), p);
        }
        return None;
    }
    let num = mod_sub(&y2, &y1, p);
    let den = mod_sub(&x2, &x1, p);
    let lam = mod_mul(&num, &mod_inv(&den, p), p);
    let x3 = mod_sub(&mod_sub(&mod_mul(&lam, &lam, p), &x1, p), &x2, p);
    let y3 = mod_sub(&mod_mul(&lam, &mod_sub(&x1, &x3, p), p), &y1, p);
    Some((x3, y3))
}

fn ec_mul(k: &BigUint, base: &(BigUint, BigUint), p: &BigUint) -> AffinePoint {
    if k.is_zero() {
        return None;
    }
    if k.is_one() {
        return Some(base.clone());
    }
    let mut acc: AffinePoint = None;
    let mut addend: AffinePoint = Some(base.clone());
    let bits = k.bits();
    for bit in 0..bits {
        if k.bit(bit) {
            acc = ec_add(acc, addend.clone(), p);
        }
        if let Some(ref cur) = addend {
            addend = ec_double(cur, p);
        }
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Deterministic 512-bit RSA PKCS#1 v1.5 RS256 JWK signing & verification roundtrip.
    #[test]
    fn verifies_rs256_jwk_and_rejects_tampered() {
        let p = BigUint::parse_bytes(
            b"FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEFFFFFC2F",
            16,
        )
        .unwrap(); // secp256k1 prime
        let q = BigUint::parse_bytes(
            b"7FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFED",
            16,
        )
        .unwrap(); // Curve25519 prime (2^255 - 19)
        let n = &p * &q;
        let phi = (&p - 1u32) * (&q - 1u32);
        let e = BigUint::from(65537u32);
        let d = mod_inv_general(&e, &phi);
        assert_eq!((&e * &d) % &phi, BigUint::one());

        let k = n.bits().div_ceil(8) as usize;
        let signing_input = b"eyJhbGciOiJSUzI1NiJ9.eyJzdWIiOiJ0ZXN0In0";
        let digest = Sha256::digest(signing_input);
        let prefix: &[u8] = &[
            0x30, 0x31, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02,
            0x01, 0x05, 0x00, 0x04, 0x20,
        ];
        let ps_len = k - 3 - prefix.len() - digest.len();
        let mut em = Vec::with_capacity(k);
        em.extend_from_slice(&[0x00, 0x01]);
        em.extend(std::iter::repeat_n(0xFF, ps_len));
        em.push(0x00);
        em.extend_from_slice(prefix);
        em.extend_from_slice(&digest);

        let sig_num = BigUint::from_bytes_be(&em).modpow(&d, &n);
        let sig_raw = sig_num.to_bytes_be();
        let mut sig = vec![0u8; k];
        sig[k - sig_raw.len()..].copy_from_slice(&sig_raw);

        let jwk_str = serde_json::json!({
            "kty": "RSA",
            "kid": "k1",
            "n": URL_SAFE_NO_PAD.encode(n.to_bytes_be()),
            "e": URL_SAFE_NO_PAD.encode(e.to_bytes_be()),
        })
        .to_string();

        assert!(verify_asymmetric(
            AsymmetricAlg::Rs256,
            &jwk_str,
            Some("k1"),
            signing_input,
            &sig
        ));
        assert!(!verify_asymmetric(
            AsymmetricAlg::Rs256,
            &jwk_str,
            Some("k1"),
            b"tampered",
            &sig
        ));
    }

    /// Official RFC 7515 Appendix A.3 (ES256) verbatim test vector.
    #[test]
    fn verifies_rfc7515_es256_vector() {
        let jwk = r#"{
            "kty":"EC",
            "crv":"P-256",
            "x":"f83OJ3D2xF1Bg8vub9tLe1gHMzV76e8Tus9uPHvRVEU",
            "y":"x_FEzRu9m36HLN_tue659LNpXW6pCyStikYjKIWI5a0"
        }"#;
        let signing_input = b"eyJhbGciOiJFUzI1NiJ9.eyJpc3MiOiJqb2UiLA0KICJleHAiOjEzMDA4MTkzODAsDQogImh0dHA6Ly9leGFtcGxlLmNvbS9pc19yb290Ijp0cnVlfQ";
        let sig_b64 = "DtEhU3ljbEg8L38VWAfUAqOyKAM6-Xx-F4GawxaepmXFCgfTjDxw5djxLa8ISlSApmWQxfKTUJqPP3-Kg6NU1Q";
        let sig = URL_SAFE_NO_PAD.decode(sig_b64).unwrap();

        assert!(verify_asymmetric(
            AsymmetricAlg::Es256,
            jwk,
            None,
            signing_input,
            &sig
        ));
        assert!(!verify_asymmetric(
            AsymmetricAlg::Es256,
            jwk,
            None,
            b"tampered.payload",
            &sig
        ));
    }

    /// Extended Euclidean inverse used only by the RS256 test key generator.
    fn mod_inv_general(a: &BigUint, m: &BigUint) -> BigUint {
        let (mut r0, mut r1) = (m.clone(), a % m);
        let (mut t0, mut t1) = (BigUint::zero(), BigUint::one());
        let (mut s0, mut s1) = (false, false); // false = +, true = -
        while !r1.is_zero() {
            let q = &r0 / &r1;
            let r2 = &r0 - &q * &r1;
            let q_t1 = &q * &t1;
            // signed t2 = t0 - q * t1
            let (t2, s2) = signed_sub(&t0, s0, &q_t1, s1);
            r0 = r1;
            r1 = r2;
            t0 = t1;
            s0 = s1;
            t1 = t2;
            s1 = s2;
        }
        if s0 { m - (t0 % m) } else { t0 % m }
    }

    fn signed_sub(a: &BigUint, sa: bool, b: &BigUint, sb: bool) -> (BigUint, bool) {
        if sa != sb {
            (a + b, sa)
        } else if a >= b {
            (a - b, sa)
        } else {
            (b - a, !sa)
        }
    }
}
