//! X.509 v1/v2/v3 certificate parser for PEM and DER inputs (zero external crypto crates).

use std::net::{Ipv4Addr, Ipv6Addr};

use jiff::Timestamp;
use jiff::civil::DateTime;
use serde::Serialize;
use sha1::{Digest as _, Sha1};
use sha2::Sha256;

use crate::encode::asn1::{
    DerReader, TAG_BIT_STRING, TAG_BOOLEAN, TAG_GENERALIZED_TIME, TAG_INTEGER, TAG_OCTET_STRING,
    TAG_SEQUENCE, TAG_SET, TAG_UTC_TIME, decode_asn1_string, format_colon_hex, parse_pem_blocks,
};
use crate::{CoreError, CoreResult};

/// Validity state of an X.509 certificate relative to the current wall clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CertValidityStatus {
    Valid,
    Expired,
    NotYetValid,
}

/// One Subject/Issuer Relative Distinguished Name attribute.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DnAttr {
    pub key: String,
    pub value: String,
}

/// Structured X.509 certificate inspection result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ParsedCert {
    pub version: u8,
    pub serial_hex: String,
    pub signature_algorithm: String,
    pub issuer: String,
    pub issuer_attrs: Vec<DnAttr>,
    pub subject: String,
    pub subject_attrs: Vec<DnAttr>,
    pub not_before: String,
    pub not_after: String,
    pub validity_status: CertValidityStatus,
    pub days_remaining: i64,
    pub public_key_algorithm: String,
    pub public_key_detail: String,
    pub is_ca: Option<bool>,
    pub path_len_constraint: Option<u32>,
    pub key_usage: Vec<String>,
    pub extended_key_usage: Vec<String>,
    pub san: Vec<String>,
    pub sha256_fingerprint: String,
    pub sha1_fingerprint: String,
    #[serde(skip)]
    pub spki_der: Vec<u8>,
}

impl ParsedCert {
    /// Serializes this certificate summary to pretty-printed JSON.
    pub fn to_pretty_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

/// Parses one or more X.509 certificates from PEM text (or raw Base64 DER).
pub fn parse_pem_certificates(input: &str) -> CoreResult<Vec<ParsedCert>> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    let blocks = parse_pem_blocks(trimmed)?;
    let cert_blocks: Vec<_> = blocks
        .into_iter()
        .filter(|b| b.label == "CERTIFICATE" || b.label == "X509 CERTIFICATE")
        .collect();

    if cert_blocks.is_empty() {
        return Err(CoreError::invalid_input(
            "No PEM CERTIFICATE block found (expected -----BEGIN CERTIFICATE-----)",
        ));
    }

    let now = Timestamp::now().as_second();
    cert_blocks
        .iter()
        .map(|b| parse_der_certificate_at(&b.der, now))
        .collect()
}

/// Parses a certificate file that may contain either PEM text or raw binary DER.
pub fn parse_certificate_bytes(bytes: &[u8]) -> CoreResult<Vec<ParsedCert>> {
    if bytes.is_empty() {
        return Err(CoreError::invalid_input("Certificate file is empty"));
    }
    if let Ok(text) = std::str::from_utf8(bytes)
        && text.contains("-----BEGIN ")
    {
        return parse_pem_certificates(text);
    }
    let now = Timestamp::now().as_second();
    Ok(vec![parse_der_certificate_at(bytes, now)?])
}

/// Parses a single DER-encoded X.509 certificate at the given reference Unix timestamp.
pub fn parse_der_certificate_at(der: &[u8], now_sec: i64) -> CoreResult<ParsedCert> {
    let mut top = DerReader::new(der);
    let cert_node = top.expect_tag(TAG_SEQUENCE)?;
    let mut cert = DerReader::new(cert_node.value);

    // TBSCertificate SEQUENCE
    let mut tbs = cert.read_sequence()?;

    // version [0] EXPLICIT Version DEFAULT v1 (0)
    let version = if tbs.peek_tag() == Some(0xA0) {
        let v_wrap = tbs.read_node()?;
        let mut vr = DerReader::new(v_wrap.value);
        let v_bytes = vr.read_uint_bytes()?;
        v_bytes.last().copied().unwrap_or(0).saturating_add(1)
    } else {
        1
    };

    // serialNumber INTEGER
    let serial_bytes = tbs.read_uint_bytes()?;
    let serial_hex = format_colon_hex(serial_bytes);

    // signature AlgorithmIdentifier
    let sig_oid = read_algorithm_oid(&mut tbs)?;
    let signature_algorithm = oid_name(&sig_oid).to_owned();

    // issuer Name
    let issuer_attrs = parse_name(&mut tbs)?;
    let issuer = format_dn(&issuer_attrs);

    // validity Validity { notBefore, notAfter }
    let mut validity = tbs.read_sequence()?;
    let (not_before_ts, not_before) = parse_x509_time(&mut validity)?;
    let (not_after_ts, not_after) = parse_x509_time(&mut validity)?;
    let (validity_status, days_remaining) = if now_sec < not_before_ts {
        (
            CertValidityStatus::NotYetValid,
            (not_before_ts - now_sec) / 86_400,
        )
    } else if now_sec > not_after_ts {
        (
            CertValidityStatus::Expired,
            -((now_sec - not_after_ts) / 86_400),
        )
    } else {
        (CertValidityStatus::Valid, (not_after_ts - now_sec) / 86_400)
    };

    // subject Name
    let subject_attrs = parse_name(&mut tbs)?;
    let subject = format_dn(&subject_attrs);

    // subjectPublicKeyInfo SubjectPublicKeyInfo
    let spki_node = tbs.expect_tag(TAG_SEQUENCE)?;
    let spki_der = spki_node.raw.to_vec();
    let (public_key_algorithm, public_key_detail) = parse_spki_summary(spki_node.value)?;

    // Optional issuerUniqueID [1], subjectUniqueID [2], extensions [3]
    let mut is_ca = None;
    let mut path_len_constraint = None;
    let mut key_usage = Vec::new();
    let mut extended_key_usage = Vec::new();
    let mut san = Vec::new();

    while !tbs.is_empty() {
        let node = tbs.read_node()?;
        if node.tag == 0xA3 {
            let mut wrap = DerReader::new(node.value);
            if let Ok(mut exts) = wrap.read_sequence() {
                while !exts.is_empty() {
                    if let Ok(mut ext) = exts.read_sequence() {
                        let Ok(oid) = ext.read_oid() else {
                            continue;
                        };
                        if ext.peek_tag() == Some(TAG_BOOLEAN) {
                            let _ = ext.read_node();
                        }
                        if let Ok(val_node) = ext.expect_tag(TAG_OCTET_STRING) {
                            parse_extension(
                                &oid,
                                val_node.value,
                                &mut is_ca,
                                &mut path_len_constraint,
                                &mut key_usage,
                                &mut extended_key_usage,
                                &mut san,
                            );
                        }
                    }
                }
            }
        }
    }

    let sha256 = Sha256::digest(cert_node.raw);
    let sha1 = Sha1::digest(cert_node.raw);

    Ok(ParsedCert {
        version,
        serial_hex,
        signature_algorithm,
        issuer,
        issuer_attrs,
        subject,
        subject_attrs,
        not_before,
        not_after,
        validity_status,
        days_remaining,
        public_key_algorithm,
        public_key_detail,
        is_ca,
        path_len_constraint,
        key_usage,
        extended_key_usage,
        san,
        sha256_fingerprint: format_colon_hex(&sha256),
        sha1_fingerprint: format_colon_hex(&sha1),
        spki_der,
    })
}

fn read_algorithm_oid(reader: &mut DerReader<'_>) -> CoreResult<String> {
    let mut alg = reader.read_sequence()?;
    alg.read_oid()
}

fn parse_name(reader: &mut DerReader<'_>) -> CoreResult<Vec<DnAttr>> {
    let mut seq = reader.read_sequence()?;
    let mut attrs = Vec::new();
    while !seq.is_empty() {
        let set_node = seq.expect_tag(TAG_SET)?;
        let mut set = DerReader::new(set_node.value);
        while !set.is_empty() {
            let mut atv = set.read_sequence()?;
            let oid = atv.read_oid()?;
            let val_node = atv.read_node()?;
            let key = dn_oid_label(&oid).to_owned();
            let value = decode_asn1_string(val_node.tag, val_node.value);
            attrs.push(DnAttr { key, value });
        }
    }
    Ok(attrs)
}

fn format_dn(attrs: &[DnAttr]) -> String {
    if attrs.is_empty() {
        return "—".to_owned();
    }
    attrs
        .iter()
        .map(|a| format!("{}={}", a.key, a.value))
        .collect::<Vec<_>>()
        .join(", ")
}

fn parse_x509_time(reader: &mut DerReader<'_>) -> CoreResult<(i64, String)> {
    let node = reader.read_node()?;
    let raw = std::str::from_utf8(node.value)
        .map_err(|_| CoreError::invalid_input("Invalid X.509 time encoding"))?;
    let body = raw.strip_suffix('Z').unwrap_or(raw);

    let (year, rest) = match node.tag {
        TAG_UTC_TIME if body.len() >= 12 => {
            let yy: i16 = body[0..2]
                .parse()
                .map_err(|_| CoreError::invalid_input("Invalid UTCTime year"))?;
            let year = if yy >= 50 { 1900 + yy } else { 2000 + yy };
            (year, &body[2..])
        }
        TAG_GENERALIZED_TIME if body.len() >= 14 => {
            let yyyy: i16 = body[0..4]
                .parse()
                .map_err(|_| CoreError::invalid_input("Invalid GeneralizedTime year"))?;
            (yyyy, &body[4..])
        }
        _ => {
            return Err(CoreError::invalid_input(format!(
                "Unsupported X.509 time format: {raw}"
            )));
        }
    };

    let month: i8 = rest[0..2]
        .parse()
        .map_err(|_| CoreError::invalid_input("Invalid X.509 month"))?;
    let day: i8 = rest[2..4]
        .parse()
        .map_err(|_| CoreError::invalid_input("Invalid X.509 day"))?;
    let hour: i8 = rest[4..6]
        .parse()
        .map_err(|_| CoreError::invalid_input("Invalid X.509 hour"))?;
    let minute: i8 = rest[6..8]
        .parse()
        .map_err(|_| CoreError::invalid_input("Invalid X.509 minute"))?;
    let second: i8 = rest[8..10]
        .parse()
        .map_err(|_| CoreError::invalid_input("Invalid X.509 second"))?;

    let dt = DateTime::new(year, month, day, hour, minute, second, 0)
        .map_err(|err| CoreError::invalid_input(format!("Invalid certificate date: {err}")))?;
    let ts = jiff::tz::TimeZone::UTC
        .to_timestamp(dt)
        .map_err(|err| CoreError::invalid_input(err.to_string()))?;
    let formatted = format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02} UTC");
    Ok((ts.as_second(), formatted))
}

fn parse_spki_summary(spki_value: &[u8]) -> CoreResult<(String, String)> {
    let mut spki = DerReader::new(spki_value);
    let mut alg_seq = spki.read_sequence()?;
    let alg_oid = alg_seq.read_oid()?;
    let param_oid = if alg_seq.peek_tag() == Some(crate::encode::asn1::TAG_OID) {
        alg_seq.read_oid().ok()
    } else {
        None
    };
    let key_bits = spki.read_bit_string_bytes().unwrap_or(&[]);

    match alg_oid.as_str() {
        "1.2.840.113549.1.1.1" => {
            let bit_len = DerReader::new(key_bits)
                .read_sequence()
                .and_then(|mut rsa| rsa.read_uint_bytes())
                .map(bit_length)
                .unwrap_or(0);
            Ok(("RSA".to_owned(), format!("{bit_len}-bit RSA")))
        }
        "1.2.840.10045.2.1" => {
            let curve = param_oid.as_deref().map(oid_name).unwrap_or("EC");
            Ok(("ECDSA".to_owned(), format!("EC ({curve})")))
        }
        "1.3.101.112" => Ok(("Ed25519".to_owned(), "256-bit Ed25519".to_owned())),
        "1.3.101.113" => Ok(("Ed448".to_owned(), "448-bit Ed448".to_owned())),
        other => Ok((
            oid_name(other).to_owned(),
            format!("{} bytes", key_bits.len()),
        )),
    }
}

fn bit_length(bytes: &[u8]) -> usize {
    let trimmed = bytes
        .iter()
        .position(|&b| b != 0)
        .map_or(&[][..], |idx| &bytes[idx..]);
    let Some(&first) = trimmed.first() else {
        return 0;
    };
    (trimmed.len() - 1) * 8 + (8 - first.leading_zeros() as usize)
}

fn parse_extension(
    oid: &str,
    data: &[u8],
    is_ca: &mut Option<bool>,
    path_len: &mut Option<u32>,
    key_usage: &mut Vec<String>,
    eku: &mut Vec<String>,
    san: &mut Vec<String>,
) {
    match oid {
        // Basic Constraints (2.5.29.19)
        "2.5.29.19" => {
            if let Ok(mut seq) = DerReader::new(data).read_sequence() {
                let mut ca = false;
                if seq.peek_tag() == Some(TAG_BOOLEAN)
                    && let Ok(node) = seq.read_node()
                {
                    ca = node.value.first().copied().unwrap_or(0) != 0;
                }
                *is_ca = Some(ca);
                if seq.peek_tag() == Some(TAG_INTEGER)
                    && let Ok(bytes) = seq.read_uint_bytes()
                {
                    let mut v = 0u32;
                    for &b in bytes {
                        v = (v << 8) | u32::from(b);
                    }
                    *path_len = Some(v);
                }
            }
        }
        // Key Usage (2.5.29.15)
        "2.5.29.15" => {
            if let Ok(node) = DerReader::new(data).expect_tag(TAG_BIT_STRING)
                && node.value.len() >= 2
            {
                let unused = usize::from(node.value[0]);
                let total_bits = (node.value.len() - 1) * 8;
                let valid_bits = total_bits.saturating_sub(unused);
                const NAMES: [&str; 9] = [
                    "Digital Signature",
                    "Content Commitment",
                    "Key Encipherment",
                    "Data Encipherment",
                    "Key Agreement",
                    "Certificate Sign",
                    "CRL Sign",
                    "Encipher Only",
                    "Decipher Only",
                ];
                for (bit, name) in NAMES.iter().enumerate() {
                    if bit < valid_bits {
                        let byte = node.value[1 + bit / 8];
                        if (byte & (0x80 >> (bit % 8))) != 0 {
                            key_usage.push((*name).to_owned());
                        }
                    }
                }
            }
        }
        // Extended Key Usage (2.5.29.37)
        "2.5.29.37" => {
            if let Ok(mut seq) = DerReader::new(data).read_sequence() {
                while !seq.is_empty() {
                    if let Ok(item_oid) = seq.read_oid() {
                        eku.push(oid_name(&item_oid).to_owned());
                    }
                }
            }
        }
        // Subject Alternative Name (2.5.29.17)
        "2.5.29.17" => {
            if let Ok(mut seq) = DerReader::new(data).read_sequence() {
                while !seq.is_empty() {
                    if let Ok(node) = seq.read_node() {
                        match node.tag {
                            0x81 => {
                                san.push(format!("Email: {}", String::from_utf8_lossy(node.value)))
                            }
                            0x82 => {
                                san.push(format!("DNS: {}", String::from_utf8_lossy(node.value)))
                            }
                            0x86 => {
                                san.push(format!("URI: {}", String::from_utf8_lossy(node.value)))
                            }
                            0x87 if node.value.len() == 4 => {
                                let ip = Ipv4Addr::new(
                                    node.value[0],
                                    node.value[1],
                                    node.value[2],
                                    node.value[3],
                                );
                                san.push(format!("IP: {ip}"));
                            }
                            0x87 if node.value.len() == 16 => {
                                let mut arr = [0u8; 16];
                                arr.copy_from_slice(node.value);
                                san.push(format!("IP: {}", Ipv6Addr::from(arr)));
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

fn dn_oid_label(oid: &str) -> &str {
    match oid {
        "2.5.4.3" => "CN",
        "2.5.4.6" => "C",
        "2.5.4.7" => "L",
        "2.5.4.8" => "ST",
        "2.5.4.10" => "O",
        "2.5.4.11" => "OU",
        "1.2.840.113549.1.9.1" => "emailAddress",
        other => other,
    }
}

fn oid_name(oid: &str) -> &str {
    match oid {
        "1.2.840.113549.1.1.5" => "SHA1withRSA",
        "1.2.840.113549.1.1.11" => "SHA256withRSA",
        "1.2.840.113549.1.1.12" => "SHA384withRSA",
        "1.2.840.113549.1.1.13" => "SHA512withRSA",
        "1.2.840.113549.1.1.10" => "RSASSA-PSS",
        "1.2.840.10045.4.3.2" => "ECDSA-SHA256",
        "1.2.840.10045.4.3.3" => "ECDSA-SHA384",
        "1.2.840.10045.4.3.4" => "ECDSA-SHA512",
        "1.3.101.112" => "Ed25519",
        "1.3.101.113" => "Ed448",
        "1.2.840.10045.3.1.7" => "P-256 / secp256r1",
        "1.3.132.0.34" => "P-384 / secp384r1",
        "1.3.132.0.35" => "P-521 / secp521r1",
        "1.3.6.1.5.5.7.3.1" => "Server Auth",
        "1.3.6.1.5.5.7.3.2" => "Client Auth",
        "1.3.6.1.5.5.7.3.3" => "Code Signing",
        "1.3.6.1.5.5.7.3.4" => "Email Protection",
        "1.3.6.1.5.5.7.3.8" => "Time Stamping",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD;

    fn der_tlv(tag: u8, body: &[u8]) -> Vec<u8> {
        let mut out = vec![tag];
        if body.len() < 128 {
            out.push(body.len() as u8);
        } else if body.len() < 256 {
            out.push(0x81);
            out.push(body.len() as u8);
        } else {
            out.push(0x82);
            out.push((body.len() >> 8) as u8);
            out.push((body.len() & 0xFF) as u8);
        }
        out.extend_from_slice(body);
        out
    }

    fn build_synthetic_v3_cert() -> Vec<u8> {
        // Version [0] EXPLICIT INTEGER 2 (v3)
        let version = der_tlv(0xA0, &der_tlv(TAG_INTEGER, &[0x02]));
        // Serial 0x01 0xAB
        let serial = der_tlv(TAG_INTEGER, &[0x01, 0xAB]);
        // sha256WithRSAEncryption
        let sig_alg = der_tlv(
            TAG_SEQUENCE,
            &der_tlv(
                crate::encode::asn1::TAG_OID,
                &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x0B],
            ),
        );
        // CN=featherkit.dev
        let cn_atv = der_tlv(
            TAG_SEQUENCE,
            &[
                der_tlv(crate::encode::asn1::TAG_OID, &[0x55, 0x04, 0x03]),
                der_tlv(crate::encode::asn1::TAG_UTF8_STRING, b"featherkit.dev"),
            ]
            .concat(),
        );
        let name = der_tlv(TAG_SEQUENCE, &der_tlv(TAG_SET, &cn_atv));
        // Validity 2025-01-01 to 2030-01-01
        let validity = der_tlv(
            TAG_SEQUENCE,
            &[
                der_tlv(TAG_UTC_TIME, b"250101000000Z"),
                der_tlv(TAG_UTC_TIME, b"300101000000Z"),
            ]
            .concat(),
        );
        // Ed25519 SPKI
        let spki = der_tlv(
            TAG_SEQUENCE,
            &[
                der_tlv(
                    TAG_SEQUENCE,
                    &der_tlv(crate::encode::asn1::TAG_OID, &[0x2B, 0x65, 0x70]),
                ),
                der_tlv(TAG_BIT_STRING, &[vec![0x00], vec![0x42; 32]].concat()),
            ]
            .concat(),
        );
        // Extensions: SAN (DNS:featherkit.dev, IP:127.0.0.1) + BasicConstraints (CA=false)
        let san_val = der_tlv(
            TAG_SEQUENCE,
            &[
                der_tlv(0x82, b"featherkit.dev"),
                der_tlv(0x87, &[127, 0, 0, 1]),
            ]
            .concat(),
        );
        let san_ext = der_tlv(
            TAG_SEQUENCE,
            &[
                der_tlv(crate::encode::asn1::TAG_OID, &[0x55, 0x1D, 0x11]),
                der_tlv(TAG_OCTET_STRING, &san_val),
            ]
            .concat(),
        );
        let bc_ext = der_tlv(
            TAG_SEQUENCE,
            &[
                der_tlv(crate::encode::asn1::TAG_OID, &[0x55, 0x1D, 0x13]),
                der_tlv(TAG_OCTET_STRING, &der_tlv(TAG_SEQUENCE, &[])),
            ]
            .concat(),
        );
        let exts = der_tlv(0xA3, &der_tlv(TAG_SEQUENCE, &[san_ext, bc_ext].concat()));

        let tbs = der_tlv(
            TAG_SEQUENCE,
            &[
                version,
                serial,
                sig_alg.clone(),
                name.clone(),
                validity,
                name,
                spki,
                exts,
            ]
            .concat(),
        );
        let sig_bits = der_tlv(TAG_BIT_STRING, &[0x00, 0xDE, 0xAD]);
        der_tlv(TAG_SEQUENCE, &[tbs, sig_alg, sig_bits].concat())
    }

    #[test]
    fn parses_synthetic_v3_pem_and_der_certificate() {
        let der = build_synthetic_v3_cert();
        let pem = format!(
            "-----BEGIN CERTIFICATE-----\n{}\n-----END CERTIFICATE-----\n",
            STANDARD.encode(&der)
        );

        let now_2026 = 1_780_000_000;
        let cert = parse_der_certificate_at(&der, now_2026).unwrap();
        assert_eq!(cert.version, 3);
        assert_eq!(cert.serial_hex, "01:AB");
        assert_eq!(cert.signature_algorithm, "SHA256withRSA");
        assert_eq!(cert.subject, "CN=featherkit.dev");
        assert_eq!(cert.validity_status, CertValidityStatus::Valid);
        assert_eq!(cert.public_key_algorithm, "Ed25519");
        assert_eq!(cert.is_ca, Some(false));
        assert_eq!(cert.san, vec!["DNS: featherkit.dev", "IP: 127.0.0.1"]);
        assert_eq!(cert.sha256_fingerprint.len(), 32 * 3 - 1);

        let from_pem = parse_pem_certificates(&pem).unwrap();
        assert_eq!(from_pem.len(), 1);
        assert_eq!(from_pem[0].subject, "CN=featherkit.dev");
    }
}
