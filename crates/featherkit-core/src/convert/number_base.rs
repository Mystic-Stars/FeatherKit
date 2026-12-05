//! Arbitrary-precision number base conversion (BIN / OCT / DEC / HEX).

use num_bigint::BigInt;
use num_traits::{Num, Signed};

use crate::{CoreError, CoreResult};

/// Input radix selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputBase {
    #[default]
    Auto,
    Bin,
    Oct,
    Dec,
    Hex,
}

/// Formatting options for number base conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NumberBaseOptions {
    pub input_base: InputBase,
    pub uppercase: bool,
    pub group_digits: bool,
}

/// Converted representations across all four standard bases.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NumberBaseOutput {
    pub bin: String,
    pub oct: String,
    pub dec: String,
    pub hex: String,
}

/// Parses `input` as an arbitrary-precision integer and converts it to BIN, OCT, DEC, and HEX.
pub fn convert_number_base(input: &str, opts: NumberBaseOptions) -> CoreResult<NumberBaseOutput> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(NumberBaseOutput::default());
    }

    let (negative, rest) = if let Some(r) = trimmed.strip_prefix('-') {
        (true, r.trim())
    } else if let Some(r) = trimmed.strip_prefix('+') {
        (false, r.trim())
    } else {
        (false, trimmed)
    };

    let cleaned: String = rest
        .chars()
        .filter(|&c| !c.is_whitespace() && c != '_' && c != ',')
        .collect();
    if cleaned.is_empty() {
        return Err(CoreError::invalid_input("No digits provided"));
    }

    let (radix, digits) = match opts.input_base {
        InputBase::Auto => {
            if let Some(d) = cleaned
                .strip_prefix("0x")
                .or_else(|| cleaned.strip_prefix("0X"))
            {
                (16, d)
            } else if let Some(d) = cleaned
                .strip_prefix("0b")
                .or_else(|| cleaned.strip_prefix("0B"))
            {
                (2, d)
            } else if let Some(d) = cleaned
                .strip_prefix("0o")
                .or_else(|| cleaned.strip_prefix("0O"))
            {
                (8, d)
            } else {
                (10, cleaned.as_str())
            }
        }
        InputBase::Bin => (
            2,
            cleaned
                .strip_prefix("0b")
                .or_else(|| cleaned.strip_prefix("0B"))
                .unwrap_or(&cleaned),
        ),
        InputBase::Oct => (
            8,
            cleaned
                .strip_prefix("0o")
                .or_else(|| cleaned.strip_prefix("0O"))
                .unwrap_or(&cleaned),
        ),
        InputBase::Dec => (10, cleaned.as_str()),
        InputBase::Hex => (
            16,
            cleaned
                .strip_prefix("0x")
                .or_else(|| cleaned.strip_prefix("0X"))
                .unwrap_or(&cleaned),
        ),
    };

    if digits.is_empty() {
        return Err(CoreError::invalid_input("Missing digits after base prefix"));
    }

    let mut value = BigInt::from_str_radix(digits, radix)
        .map_err(|err| CoreError::invalid_input(format!("Invalid base-{radix} integer: {err}")))?;
    if negative && value.is_positive() {
        value = -value;
    }

    Ok(NumberBaseOutput {
        bin: format_radix(&value, 2, opts.uppercase, opts.group_digits, 4),
        oct: format_radix(&value, 8, opts.uppercase, opts.group_digits, 4),
        dec: format_radix(&value, 10, opts.uppercase, opts.group_digits, 3),
        hex: format_radix(&value, 16, opts.uppercase, opts.group_digits, 4),
    })
}

fn format_radix(
    value: &BigInt,
    radix: u32,
    uppercase: bool,
    group_digits: bool,
    group_size: usize,
) -> String {
    let sign = if value.is_negative() { "-" } else { "" };
    let mut digits = value.abs().to_str_radix(radix);
    if uppercase {
        digits.make_ascii_uppercase();
    }
    if !group_digits || digits.len() <= group_size {
        return format!("{sign}{digits}");
    }
    let mut grouped = String::with_capacity(digits.len() + digits.len() / group_size + 1);
    grouped.push_str(sign);
    let rem = digits.len() % group_size;
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (i >= rem && (i - rem).is_multiple_of(group_size)) {
            grouped.push(' ');
        }
        grouped.push(ch);
    }
    grouped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_detect_and_grouping() {
        let out = convert_number_base(
            "0xDEAD_BEEF",
            NumberBaseOptions {
                input_base: InputBase::Auto,
                uppercase: true,
                group_digits: true,
            },
        )
        .unwrap();
        assert_eq!(out.hex, "DEAD BEEF");
        assert_eq!(out.dec, "3 735 928 559");
        assert_eq!(out.bin, "1101 1110 1010 1101 1011 1110 1110 1111");
    }

    #[test]
    fn negative_and_arbitrary_precision() {
        let huge = "-1234567890123456789012345678901234567890";
        let out = convert_number_base(huge, NumberBaseOptions::default()).unwrap();
        assert_eq!(out.dec, huge);
        assert!(out.hex.starts_with('-'));

        let roundtrip = convert_number_base(
            &out.hex,
            NumberBaseOptions {
                input_base: InputBase::Hex,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(roundtrip.dec, huge);
    }

    #[test]
    fn invalid_digits_error() {
        assert!(
            convert_number_base(
                "102",
                NumberBaseOptions {
                    input_base: InputBase::Bin,
                    ..Default::default()
                }
            )
            .is_err()
        );
    }
}
