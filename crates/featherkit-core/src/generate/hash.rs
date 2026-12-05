//! Cryptographic hashes, CRC32 checksum, HMAC, and streaming file hashing.

use std::fmt::Write as _;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use crc32fast::Hasher as Crc32Hasher;
use hmac::digest::Digest;
use hmac::{Hmac, KeyInit, Mac, SimpleHmac};
use md5::Md5;
use sha1::Sha1;
use sha2::{Sha256, Sha384, Sha512};
use sha3::{Sha3_256, Sha3_512};

use crate::CoreResult;

/// Supported hash and checksum algorithms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HashAlgorithm {
    Md5,
    Sha1,
    Sha256,
    Sha384,
    Sha512,
    Sha3_256,
    Sha3_512,
    Crc32,
}

impl HashAlgorithm {
    /// All algorithms in display order.
    pub const ALL: &'static [HashAlgorithm] = &[
        Self::Md5,
        Self::Sha1,
        Self::Sha256,
        Self::Sha384,
        Self::Sha512,
        Self::Sha3_256,
        Self::Sha3_512,
        Self::Crc32,
    ];

    /// Display label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Md5 => "MD5",
            Self::Sha1 => "SHA-1",
            Self::Sha256 => "SHA-256",
            Self::Sha384 => "SHA-384",
            Self::Sha512 => "SHA-512",
            Self::Sha3_256 => "SHA3-256",
            Self::Sha3_512 => "SHA3-512",
            Self::Crc32 => "CRC32",
        }
    }

    /// Whether this algorithm supports keyed HMAC mode.
    pub const fn supports_hmac(self) -> bool {
        !matches!(self, Self::Crc32)
    }
}

/// Options controlling hash computation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HashOptions {
    pub algorithms: Vec<HashAlgorithm>,
    pub uppercase: bool,
    pub hmac_enabled: bool,
    pub hmac_key: String,
}

impl Default for HashOptions {
    fn default() -> Self {
        Self {
            algorithms: vec![
                HashAlgorithm::Md5,
                HashAlgorithm::Sha1,
                HashAlgorithm::Sha256,
                HashAlgorithm::Sha512,
            ],
            uppercase: false,
            hmac_enabled: false,
            hmac_key: String::new(),
        }
    }
}

/// One computed digest result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HashEntry {
    pub algorithm: HashAlgorithm,
    pub digest: String,
}

/// Computes selected hashes or HMACs for in-memory bytes.
pub fn hash_bytes(data: &[u8], opts: &HashOptions) -> Vec<HashEntry> {
    let mut state = StreamHashers::new(opts);
    state.update(data);
    state.finalize(opts.uppercase)
}

/// Streams a file in 64 KiB chunks, computing all selected hashes while reporting progress `0.0..=1.0`.
pub fn hash_file(
    path: &Path,
    opts: &HashOptions,
    mut on_progress: impl FnMut(f64),
) -> CoreResult<Vec<HashEntry>> {
    let mut file = File::open(path)?;
    let total = file.metadata().map(|m| m.len()).unwrap_or(0);
    let mut state = StreamHashers::new(opts);
    let mut buf = [0u8; 64 * 1024];
    let mut read_total: u64 = 0;
    let mut last_reported: f64 = -1.0;

    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        state.update(&buf[..n]);
        read_total += n as u64;
        if total > 0 {
            let frac = (read_total as f64 / total as f64).min(1.0);
            if frac - last_reported >= 0.02 || read_total == total {
                on_progress(frac);
                last_reported = frac;
            }
        }
    }
    on_progress(1.0);
    Ok(state.finalize(opts.uppercase))
}

/// Checks whether a computed digest matches an expected user-pasted hash (case- and whitespace-insensitive).
pub fn digests_match(computed: &str, expected: &str) -> bool {
    let exp: String = expected
        .chars()
        .filter(|c| !c.is_ascii_whitespace())
        .collect();
    !exp.is_empty() && computed.eq_ignore_ascii_case(&exp)
}

enum OneHasher {
    PlainMd5(Md5),
    PlainSha1(Sha1),
    PlainSha256(Sha256),
    PlainSha384(Sha384),
    PlainSha512(Sha512),
    PlainSha3_256(Sha3_256),
    PlainSha3_512(Sha3_512),
    PlainCrc32(Crc32Hasher),
    HmacMd5(Hmac<Md5>),
    HmacSha1(Hmac<Sha1>),
    HmacSha256(Hmac<Sha256>),
    HmacSha384(Hmac<Sha384>),
    HmacSha512(Hmac<Sha512>),
    HmacSha3_256(SimpleHmac<Sha3_256>),
    HmacSha3_512(SimpleHmac<Sha3_512>),
}

struct StreamHashers {
    items: Vec<(HashAlgorithm, OneHasher)>,
}

impl StreamHashers {
    fn new(opts: &HashOptions) -> Self {
        let key = opts.hmac_key.as_bytes();
        let mut items = Vec::with_capacity(opts.algorithms.len());
        for &alg in &opts.algorithms {
            if opts.hmac_enabled && !alg.supports_hmac() {
                continue;
            }
            let hasher = if opts.hmac_enabled {
                match alg {
                    HashAlgorithm::Md5 => {
                        OneHasher::HmacMd5(Hmac::<Md5>::new_from_slice(key).expect("hmac key"))
                    }
                    HashAlgorithm::Sha1 => {
                        OneHasher::HmacSha1(Hmac::<Sha1>::new_from_slice(key).expect("hmac key"))
                    }
                    HashAlgorithm::Sha256 => OneHasher::HmacSha256(
                        Hmac::<Sha256>::new_from_slice(key).expect("hmac key"),
                    ),
                    HashAlgorithm::Sha384 => OneHasher::HmacSha384(
                        Hmac::<Sha384>::new_from_slice(key).expect("hmac key"),
                    ),
                    HashAlgorithm::Sha512 => OneHasher::HmacSha512(
                        Hmac::<Sha512>::new_from_slice(key).expect("hmac key"),
                    ),
                    HashAlgorithm::Sha3_256 => OneHasher::HmacSha3_256(
                        SimpleHmac::<Sha3_256>::new_from_slice(key).expect("hmac key"),
                    ),
                    HashAlgorithm::Sha3_512 => OneHasher::HmacSha3_512(
                        SimpleHmac::<Sha3_512>::new_from_slice(key).expect("hmac key"),
                    ),
                    HashAlgorithm::Crc32 => unreachable!(),
                }
            } else {
                match alg {
                    HashAlgorithm::Md5 => OneHasher::PlainMd5(Md5::new()),
                    HashAlgorithm::Sha1 => OneHasher::PlainSha1(Sha1::new()),
                    HashAlgorithm::Sha256 => OneHasher::PlainSha256(Sha256::new()),
                    HashAlgorithm::Sha384 => OneHasher::PlainSha384(Sha384::new()),
                    HashAlgorithm::Sha512 => OneHasher::PlainSha512(Sha512::new()),
                    HashAlgorithm::Sha3_256 => OneHasher::PlainSha3_256(Sha3_256::new()),
                    HashAlgorithm::Sha3_512 => OneHasher::PlainSha3_512(Sha3_512::new()),
                    HashAlgorithm::Crc32 => OneHasher::PlainCrc32(Crc32Hasher::new()),
                }
            };
            items.push((alg, hasher));
        }
        Self { items }
    }

    fn update(&mut self, data: &[u8]) {
        for (_, h) in &mut self.items {
            match h {
                OneHasher::PlainMd5(x) => x.update(data),
                OneHasher::PlainSha1(x) => x.update(data),
                OneHasher::PlainSha256(x) => x.update(data),
                OneHasher::PlainSha384(x) => x.update(data),
                OneHasher::PlainSha512(x) => x.update(data),
                OneHasher::PlainSha3_256(x) => x.update(data),
                OneHasher::PlainSha3_512(x) => x.update(data),
                OneHasher::PlainCrc32(x) => x.update(data),
                OneHasher::HmacMd5(x) => x.update(data),
                OneHasher::HmacSha1(x) => x.update(data),
                OneHasher::HmacSha256(x) => x.update(data),
                OneHasher::HmacSha384(x) => x.update(data),
                OneHasher::HmacSha512(x) => x.update(data),
                OneHasher::HmacSha3_256(x) => x.update(data),
                OneHasher::HmacSha3_512(x) => x.update(data),
            }
        }
    }

    fn finalize(self, uppercase: bool) -> Vec<HashEntry> {
        self.items
            .into_iter()
            .map(|(algorithm, h)| {
                let bytes: Vec<u8> = match h {
                    OneHasher::PlainMd5(x) => x.finalize().to_vec(),
                    OneHasher::PlainSha1(x) => x.finalize().to_vec(),
                    OneHasher::PlainSha256(x) => x.finalize().to_vec(),
                    OneHasher::PlainSha384(x) => x.finalize().to_vec(),
                    OneHasher::PlainSha512(x) => x.finalize().to_vec(),
                    OneHasher::PlainSha3_256(x) => x.finalize().to_vec(),
                    OneHasher::PlainSha3_512(x) => x.finalize().to_vec(),
                    OneHasher::PlainCrc32(x) => x.finalize().to_be_bytes().to_vec(),
                    OneHasher::HmacMd5(x) => x.finalize().into_bytes().to_vec(),
                    OneHasher::HmacSha1(x) => x.finalize().into_bytes().to_vec(),
                    OneHasher::HmacSha256(x) => x.finalize().into_bytes().to_vec(),
                    OneHasher::HmacSha384(x) => x.finalize().into_bytes().to_vec(),
                    OneHasher::HmacSha512(x) => x.finalize().into_bytes().to_vec(),
                    OneHasher::HmacSha3_256(x) => x.finalize().into_bytes().to_vec(),
                    OneHasher::HmacSha3_512(x) => x.finalize().into_bytes().to_vec(),
                };
                HashEntry {
                    algorithm,
                    digest: encode_hex(&bytes, uppercase),
                }
            })
            .collect()
    }
}

fn encode_hex(bytes: &[u8], uppercase: bool) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        if uppercase {
            let _ = write!(out, "{b:02X}");
        } else {
            let _ = write!(out, "{b:02x}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_test_vectors() {
        let opts = HashOptions {
            algorithms: HashAlgorithm::ALL.to_vec(),
            uppercase: false,
            hmac_enabled: false,
            hmac_key: String::new(),
        };
        let res = hash_bytes(b"hello", &opts);
        let get = |a| {
            res.iter()
                .find(|e| e.algorithm == a)
                .unwrap()
                .digest
                .as_str()
        };
        assert_eq!(get(HashAlgorithm::Md5), "5d41402abc4b2a76b9719d911017c592");
        assert_eq!(
            get(HashAlgorithm::Sha1),
            "aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d"
        );
        assert_eq!(
            get(HashAlgorithm::Sha256),
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
        assert_eq!(get(HashAlgorithm::Crc32), "3610a686");
    }

    #[test]
    fn hmac_sha256_vector() {
        let opts = HashOptions {
            algorithms: vec![HashAlgorithm::Sha256, HashAlgorithm::Crc32],
            uppercase: true,
            hmac_enabled: true,
            hmac_key: "key".to_owned(),
        };
        let res = hash_bytes(b"The quick brown fox jumps over the lazy dog", &opts);
        assert_eq!(res.len(), 1); // CRC32 skipped in HMAC mode
        assert!(digests_match(
            &res[0].digest,
            "f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8"
        ));
    }
}
