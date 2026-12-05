//! Minimal zero-dependency ASN.1 DER and PEM parser shared by X.509 and JWT key verification.

use std::fmt::Write as _;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use crate::{CoreError, CoreResult};

pub const TAG_BOOLEAN: u8 = 0x01;
pub const TAG_INTEGER: u8 = 0x02;
pub const TAG_BIT_STRING: u8 = 0x03;
pub const TAG_OCTET_STRING: u8 = 0x04;
pub const TAG_OID: u8 = 0x06;
pub const TAG_UTF8_STRING: u8 = 0x0C;
pub const TAG_PRINTABLE_STRING: u8 = 0x13;
pub const TAG_T61_STRING: u8 = 0x14;
pub const TAG_IA5_STRING: u8 = 0x16;
pub const TAG_UTC_TIME: u8 = 0x17;
pub const TAG_GENERALIZED_TIME: u8 = 0x18;
pub const TAG_BMP_STRING: u8 = 0x1E;
pub const TAG_SEQUENCE: u8 = 0x30;
pub const TAG_SET: u8 = 0x31;

/// One decoded PEM block (`-----BEGIN <label>-----` ... `-----END <label>-----`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PemBlock {
    pub label: String,
    pub der: Vec<u8>,
}

/// Extracts all PEM blocks present in `input`.
pub fn parse_pem_blocks(input: &str) -> CoreResult<Vec<PemBlock>> {
    let mut blocks = Vec::new();
    let mut current_label: Option<String> = None;
    let mut b64 = String::new();

    for raw_line in input.lines() {
        let line = raw_line.trim();
        if let Some(rest) = line.strip_prefix("-----BEGIN ")
            && let Some(label) = rest.strip_suffix("-----")
        {
            current_label = Some(label.trim().to_owned());
            b64.clear();
            continue;
        }
        if let Some(ref label) = current_label {
            if let Some(rest) = line.strip_prefix("-----END ")
                && let Some(end_label) = rest.strip_suffix("-----")
                && end_label.trim() == label
            {
                let der = STANDARD.decode(&b64).map_err(|err| {
                    CoreError::invalid_input(format!(
                        "Invalid Base64 in PEM block ({label}): {err}"
                    ))
                })?;
                blocks.push(PemBlock {
                    label: label.clone(),
                    der,
                });
                current_label = None;
                b64.clear();
                continue;
            }
            if !line.is_empty() && !line.contains(':') {
                b64.push_str(line);
            }
        }
    }

    Ok(blocks)
}

/// One parsed DER TLV node referencing a slice of the original buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DerNode<'a> {
    pub tag: u8,
    pub value: &'a [u8],
    pub raw: &'a [u8],
}

/// Stateful reader over a DER byte slice.
#[derive(Debug, Clone, Copy)]
pub struct DerReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> DerReader<'a> {
    pub const fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    pub const fn is_empty(&self) -> bool {
        self.pos >= self.data.len()
    }

    pub fn peek_tag(&self) -> Option<u8> {
        self.data.get(self.pos).copied()
    }

    /// Reads the next TLV node without skipping trailing data.
    pub fn read_node(&mut self) -> CoreResult<DerNode<'a>> {
        let start = self.pos;
        let tag = *self
            .data
            .get(self.pos)
            .ok_or_else(|| CoreError::invalid_input("Unexpected end of DER input"))?;
        self.pos += 1;

        let len_byte = *self
            .data
            .get(self.pos)
            .ok_or_else(|| CoreError::invalid_input("Unexpected end of DER length"))?;
        self.pos += 1;

        let len = if (len_byte & 0x80) == 0 {
            usize::from(len_byte)
        } else {
            let count = usize::from(len_byte & 0x7F);
            if count == 0 || count > 4 {
                return Err(CoreError::invalid_input(
                    "Unsupported or indefinite DER length encoding",
                ));
            }
            if self.pos + count > self.data.len() {
                return Err(CoreError::invalid_input("Truncated DER length bytes"));
            }
            let mut val = 0usize;
            for &b in &self.data[self.pos..self.pos + count] {
                val = (val << 8) | usize::from(b);
            }
            self.pos += count;
            val
        };

        let end = self
            .pos
            .checked_add(len)
            .ok_or_else(|| CoreError::invalid_input("DER length overflow"))?;
        if end > self.data.len() {
            return Err(CoreError::invalid_input(
                "DER element extends past end of buffer",
            ));
        }

        let value = &self.data[self.pos..end];
        let raw = &self.data[start..end];
        self.pos = end;
        Ok(DerNode { tag, value, raw })
    }

    /// Reads the next TLV node and validates that its tag equals `expected`.
    pub fn expect_tag(&mut self, expected: u8) -> CoreResult<DerNode<'a>> {
        let node = self.read_node()?;
        if node.tag != expected {
            return Err(CoreError::invalid_input(format!(
                "Expected DER tag 0x{expected:02X}, found 0x{:02X}",
                node.tag
            )));
        }
        Ok(node)
    }

    /// Reads a SEQUENCE and returns a nested reader over its contents.
    pub fn read_sequence(&mut self) -> CoreResult<DerReader<'a>> {
        Ok(DerReader::new(self.expect_tag(TAG_SEQUENCE)?.value))
    }

    /// Reads an unsigned big-endian INTEGER, stripping a single leading zero sign byte.
    pub fn read_uint_bytes(&mut self) -> CoreResult<&'a [u8]> {
        let val = self.expect_tag(TAG_INTEGER)?.value;
        if val.is_empty() {
            return Err(CoreError::invalid_input("Empty DER INTEGER"));
        }
        Ok(val.strip_prefix(&[0x00]).unwrap_or(val))
    }

    /// Reads a BIT STRING and returns its content bytes (validating unused bits == 0).
    pub fn read_bit_string_bytes(&mut self) -> CoreResult<&'a [u8]> {
        let val = self.expect_tag(TAG_BIT_STRING)?.value;
        if val.is_empty() {
            return Err(CoreError::invalid_input("Empty DER BIT STRING"));
        }
        if val[0] != 0 {
            return Err(CoreError::invalid_input(
                "Non-byte-aligned DER BIT STRING is unsupported",
            ));
        }
        Ok(&val[1..])
    }

    /// Reads an OBJECT IDENTIFIER into dotted decimal string form (e.g. `"1.2.840.113549.1.1.1"`).
    pub fn read_oid(&mut self) -> CoreResult<String> {
        decode_oid(self.expect_tag(TAG_OID)?.value)
    }
}

/// Decodes DER OBJECT IDENTIFIER value bytes into dotted notation.
pub fn decode_oid(bytes: &[u8]) -> CoreResult<String> {
    if bytes.is_empty() {
        return Err(CoreError::invalid_input("Empty DER OID"));
    }
    let first = bytes[0];
    let (arc0, arc1) = if first < 40 {
        (0u32, u32::from(first))
    } else if first < 80 {
        (1u32, u32::from(first - 40))
    } else {
        (2u32, u32::from(first - 80))
    };

    let mut out = format!("{arc0}.{arc1}");
    let mut acc: u64 = 0;
    let mut in_arc = false;
    for &b in &bytes[1..] {
        in_arc = true;
        acc = (acc << 7) | u64::from(b & 0x7F);
        if (b & 0x80) == 0 {
            let _ = write!(out, ".{acc}");
            acc = 0;
            in_arc = false;
        }
    }
    if in_arc {
        return Err(CoreError::invalid_input("Truncated DER OID arc"));
    }
    Ok(out)
}

/// Formats bytes as uppercase colon-separated hex (e.g. `"AB:CD:EF"`).
pub fn format_colon_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 3);
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 {
            out.push(':');
        }
        let _ = write!(out, "{b:02X}");
    }
    out
}

/// Decodes common ASN.1 string value bytes into UTF-8.
pub fn decode_asn1_string(tag: u8, bytes: &[u8]) -> String {
    match tag {
        TAG_BMP_STRING if bytes.len().is_multiple_of(2) => {
            let u16s: Vec<u16> = bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_be_bytes([c[0], c[1]]))
                .collect();
            String::from_utf16_lossy(&u16s)
        }
        TAG_T61_STRING => bytes.iter().map(|&b| char::from(b)).collect(),
        TAG_UTF8_STRING | TAG_PRINTABLE_STRING | TAG_IA5_STRING => {
            String::from_utf8_lossy(bytes).into_owned()
        }
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_oid_and_pem_block() {
        // 1.2.840.113549.1.1.11 (sha256WithRSAEncryption)
        let oid = decode_oid(&[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x0B]).unwrap();
        assert_eq!(oid, "1.2.840.113549.1.1.11");

        let pem = "-----BEGIN TEST-----\nAQID\n-----END TEST-----\n";
        let blocks = parse_pem_blocks(pem).unwrap();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].label, "TEST");
        assert_eq!(blocks[0].der, vec![1, 2, 3]);
    }
}
