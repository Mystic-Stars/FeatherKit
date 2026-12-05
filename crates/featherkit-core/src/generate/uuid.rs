//! UUID (v4, v7, Nil) & ULID generator and UUID metadata inspector.

use jiff::Timestamp;
use ulid::Ulid;
use uuid::Uuid;

use crate::{CoreError, CoreResult};

/// Kind of identifier to generate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IdKind {
    #[default]
    UuidV4,
    UuidV7,
    Ulid,
    Nil,
}

/// Options for batch ID generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UuidOptions {
    pub kind: IdKind,
    pub count: usize,
    pub hyphens: bool,
    pub uppercase: bool,
    pub braces: bool,
}

impl Default for UuidOptions {
    fn default() -> Self {
        Self {
            kind: IdKind::UuidV4,
            count: 5,
            hyphens: true,
            uppercase: false,
            braces: false,
        }
    }
}

/// Parsed details of an existing UUID string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UuidInfo {
    pub standard: String,
    pub version: String,
    pub variant: String,
    pub v7_timestamp: Option<String>,
}

/// Generates `opts.count` (clamped to `1..=1000`) IDs joined by newlines.
pub fn generate_ids(opts: UuidOptions) -> Vec<String> {
    let count = opts.count.clamp(1, 1000);
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let mut s = match opts.kind {
            IdKind::UuidV4 => format_uuid(Uuid::new_v4(), opts),
            IdKind::UuidV7 => format_uuid(Uuid::now_v7(), opts),
            IdKind::Nil => format_uuid(Uuid::nil(), opts),
            IdKind::Ulid => {
                let mut u = Ulid::generate().to_string();
                if !opts.uppercase {
                    // ULID canonical form is uppercase Crockford Base32; keep uppercase by default,
                    // allow lowercase if user turns uppercase off? Actually keep canonical uppercase
                    // unless explicitly desired; let's respect uppercase toggle for consistency.
                    u.make_ascii_lowercase();
                }
                if opts.braces { format!("{{{u}}}") } else { u }
            }
        };
        if opts.kind != IdKind::Ulid && opts.uppercase {
            s.make_ascii_uppercase();
        }
        out.push(s);
    }
    out
}

fn format_uuid(id: Uuid, opts: UuidOptions) -> String {
    let body = if opts.hyphens {
        id.hyphenated().to_string()
    } else {
        id.simple().to_string()
    };
    if opts.braces {
        format!("{{{body}}}")
    } else {
        body
    }
}

/// Inspects an existing UUID string (accepting hyphenated, simple, braced, or URN forms).
pub fn inspect_uuid(input: &str) -> CoreResult<UuidInfo> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(CoreError::invalid_input("Empty UUID input"));
    }
    let id = Uuid::parse_str(trimmed)
        .map_err(|err| CoreError::invalid_input(format!("Invalid UUID: {err}")))?;

    let version_num = id.get_version_num();
    let version = if id.is_nil() {
        "Nil (0)".to_owned()
    } else if id.is_max() {
        "Max (all ones)".to_owned()
    } else {
        format!("Version {version_num} ({:?})", id.get_version())
    };
    let variant = format!("{:?}", id.get_variant());

    let v7_timestamp = if version_num == 7 {
        let bytes = id.as_bytes();
        let ms = ((bytes[0] as i64) << 40)
            | ((bytes[1] as i64) << 32)
            | ((bytes[2] as i64) << 24)
            | ((bytes[3] as i64) << 16)
            | ((bytes[4] as i64) << 8)
            | (bytes[5] as i64);
        Timestamp::from_millisecond(ms)
            .ok()
            .map(|ts| format!("{ts} ({ms} ms)"))
    } else {
        None
    };

    Ok(UuidInfo {
        standard: id.hyphenated().to_string(),
        version,
        variant,
        v7_timestamp,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_uuid_v4_v7_and_ulid() {
        let v4s = generate_ids(UuidOptions {
            kind: IdKind::UuidV4,
            count: 3,
            hyphens: true,
            uppercase: true,
            braces: true,
        });
        assert_eq!(v4s.len(), 3);
        for s in &v4s {
            assert!(s.starts_with('{') && s.ends_with('}'));
            let info = inspect_uuid(s).unwrap();
            assert!(info.version.contains("Version 4"));
        }

        let v7s = generate_ids(UuidOptions {
            kind: IdKind::UuidV7,
            count: 1,
            ..Default::default()
        });
        let info = inspect_uuid(&v7s[0]).unwrap();
        assert!(info.version.contains("Version 7"));
        assert!(info.v7_timestamp.is_some());

        let ulids = generate_ids(UuidOptions {
            kind: IdKind::Ulid,
            count: 2,
            uppercase: true,
            ..Default::default()
        });
        assert_eq!(ulids[0].len(), 26);
    }

    #[test]
    fn invalid_uuid_fails() {
        assert!(inspect_uuid("not-a-uuid").is_err());
    }
}
