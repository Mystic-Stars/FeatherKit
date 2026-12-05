//! Cryptographically secure password generator with entropy estimation.

use rand::RngExt;
use rand::seq::SliceRandom;

use crate::{CoreError, CoreResult};

/// Default symbol character set.
pub const DEFAULT_SYMBOLS: &str = "!@#$%^&*()-_=+[]{}|;:,.<>?";

const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
const DIGITS: &str = "0123456789";
const AMBIGUOUS: &str = "0O1lI|";

/// Configuration for [`generate_passwords`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordOptions {
    pub length: usize,
    pub count: usize,
    pub uppercase: bool,
    pub lowercase: bool,
    pub digits: bool,
    pub symbols: bool,
    pub exclude_ambiguous: bool,
    pub custom_symbols: String,
}

impl Default for PasswordOptions {
    fn default() -> Self {
        Self {
            length: 16,
            count: 5,
            uppercase: true,
            lowercase: true,
            digits: true,
            symbols: true,
            exclude_ambiguous: false,
            custom_symbols: DEFAULT_SYMBOLS.to_owned(),
        }
    }
}

/// Strength category derived from entropy bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrengthLevel {
    Weak,
    Fair,
    Good,
    Strong,
    VeryStrong,
}

/// Password generation output plus pool entropy metadata.
#[derive(Debug, Clone, PartialEq)]
pub struct PasswordBatch {
    pub passwords: Vec<String>,
    pub pool_size: usize,
    pub entropy_bits: f64,
    pub strength: StrengthLevel,
}

/// Generates CSPRNG passwords satisfying `opts` and computes theoretical entropy.
pub fn generate_passwords(opts: &PasswordOptions) -> CoreResult<PasswordBatch> {
    let length = opts.length.clamp(4, 128);
    let count = opts.count.clamp(1, 100);

    let filter = |s: &str| -> Vec<char> {
        let mut chars: Vec<char> = s
            .chars()
            .filter(|c| !opts.exclude_ambiguous || !AMBIGUOUS.contains(*c))
            .collect();
        chars.sort_unstable();
        chars.dedup();
        chars
    };

    let mut groups: Vec<Vec<char>> = Vec::new();
    if opts.uppercase {
        let g = filter(UPPER);
        if !g.is_empty() {
            groups.push(g);
        }
    }
    if opts.lowercase {
        let g = filter(LOWER);
        if !g.is_empty() {
            groups.push(g);
        }
    }
    if opts.digits {
        let g = filter(DIGITS);
        if !g.is_empty() {
            groups.push(g);
        }
    }
    if opts.symbols {
        let sym_src = if opts.custom_symbols.is_empty() {
            DEFAULT_SYMBOLS
        } else {
            &opts.custom_symbols
        };
        let g = filter(sym_src);
        if !g.is_empty() {
            groups.push(g);
        }
    }

    if groups.is_empty() {
        return Err(CoreError::invalid_option(
            "Select at least one character group",
        ));
    }

    let mut pool: Vec<char> = groups.iter().flatten().copied().collect();
    pool.sort_unstable();
    pool.dedup();

    let pool_size = pool.len();
    let entropy_bits = (length as f64) * (pool_size as f64).log2();
    let strength = classify_strength(entropy_bits);

    let mut rng = rand::rng();
    let mut passwords = Vec::with_capacity(count);
    for _ in 0..count {
        let mut chars = Vec::with_capacity(length);
        // Ensure at least one character from each active class when length allows
        if length >= groups.len() {
            for group in &groups {
                chars.push(group[rng.random_range(0..group.len())]);
            }
        }
        while chars.len() < length {
            chars.push(pool[rng.random_range(0..pool.len())]);
        }
        chars.shuffle(&mut rng);
        passwords.push(chars.into_iter().collect());
    }

    Ok(PasswordBatch {
        passwords,
        pool_size,
        entropy_bits,
        strength,
    })
}

fn classify_strength(bits: f64) -> StrengthLevel {
    if bits < 40.0 {
        StrengthLevel::Weak
    } else if bits < 60.0 {
        StrengthLevel::Fair
    } else if bits < 80.0 {
        StrengthLevel::Good
    } else if bits < 100.0 {
        StrengthLevel::Strong
    } else {
        StrengthLevel::VeryStrong
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn satisfies_length_and_excludes_ambiguous() {
        let opts = PasswordOptions {
            length: 24,
            count: 10,
            uppercase: true,
            lowercase: true,
            digits: true,
            symbols: false,
            exclude_ambiguous: true,
            custom_symbols: String::new(),
        };
        let batch = generate_passwords(&opts).unwrap();
        assert_eq!(batch.passwords.len(), 10);
        assert!(batch.entropy_bits > 100.0);
        for pw in &batch.passwords {
            assert_eq!(pw.chars().count(), 24);
            assert!(pw.chars().all(|c| !AMBIGUOUS.contains(c)));
            assert!(pw.chars().any(|c| c.is_ascii_uppercase()));
            assert!(pw.chars().any(|c| c.is_ascii_lowercase()));
            assert!(pw.chars().any(|c| c.is_ascii_digit()));
        }
    }

    #[test]
    fn errors_when_no_group_enabled() {
        let opts = PasswordOptions {
            uppercase: false,
            lowercase: false,
            digits: false,
            symbols: false,
            ..Default::default()
        };
        assert!(generate_passwords(&opts).is_err());
    }
}
