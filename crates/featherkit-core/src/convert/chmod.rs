//! Unix / POSIX file permission (chmod) bitmask, octal, and symbolic converter.

use crate::{CoreError, CoreResult};

/// Full 12-bit Unix permission mode (special bits + owner/group/other rwx).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChmodMode {
    pub setuid: bool,
    pub setgid: bool,
    pub sticky: bool,
    pub owner_r: bool,
    pub owner_w: bool,
    pub owner_x: bool,
    pub group_r: bool,
    pub group_w: bool,
    pub group_x: bool,
    pub other_r: bool,
    pub other_w: bool,
    pub other_x: bool,
}

impl Default for ChmodMode {
    fn default() -> Self {
        Self::from_bits(0o755)
    }
}

impl ChmodMode {
    /// Constructs a [`ChmodMode`] from the lower 12 permission bits (`0o0000..=0o7777`).
    pub const fn from_bits(bits: u16) -> Self {
        Self {
            setuid: (bits & 0o4000) != 0,
            setgid: (bits & 0o2000) != 0,
            sticky: (bits & 0o1000) != 0,
            owner_r: (bits & 0o0400) != 0,
            owner_w: (bits & 0o0200) != 0,
            owner_x: (bits & 0o0100) != 0,
            group_r: (bits & 0o0040) != 0,
            group_w: (bits & 0o0020) != 0,
            group_x: (bits & 0o0010) != 0,
            other_r: (bits & 0o0004) != 0,
            other_w: (bits & 0o0002) != 0,
            other_x: (bits & 0o0001) != 0,
        }
    }

    /// Returns the packed 12-bit permission mask.
    pub const fn bits(self) -> u16 {
        (if self.setuid { 0o4000 } else { 0 })
            | (if self.setgid { 0o2000 } else { 0 })
            | (if self.sticky { 0o1000 } else { 0 })
            | (if self.owner_r { 0o0400 } else { 0 })
            | (if self.owner_w { 0o0200 } else { 0 })
            | (if self.owner_x { 0o0100 } else { 0 })
            | (if self.group_r { 0o0040 } else { 0 })
            | (if self.group_w { 0o0020 } else { 0 })
            | (if self.group_x { 0o0010 } else { 0 })
            | (if self.other_r { 0o0004 } else { 0 })
            | (if self.other_w { 0o0002 } else { 0 })
            | (if self.other_x { 0o0001 } else { 0 })
    }

    /// Returns the 3-digit octal string when no special bits are set, or 4 digits otherwise.
    pub fn octal(self) -> String {
        let bits = self.bits();
        if bits >= 0o1000 {
            format!("{bits:04o}")
        } else {
            format!("{bits:03o}")
        }
    }

    /// Always returns the 4-digit zero-padded octal string (e.g. `"0755"`).
    pub fn octal_padded(self) -> String {
        format!("{:04o}", self.bits())
    }

    /// Returns the 9-character `ls -l` permission string (e.g. `"rwxr-xr-x"`).
    pub fn symbolic(self) -> String {
        let mut s = String::with_capacity(9);
        s.push(if self.owner_r { 'r' } else { '-' });
        s.push(if self.owner_w { 'w' } else { '-' });
        s.push(match (self.owner_x, self.setuid) {
            (true, true) => 's',
            (false, true) => 'S',
            (true, false) => 'x',
            (false, false) => '-',
        });
        s.push(if self.group_r { 'r' } else { '-' });
        s.push(if self.group_w { 'w' } else { '-' });
        s.push(match (self.group_x, self.setgid) {
            (true, true) => 's',
            (false, true) => 'S',
            (true, false) => 'x',
            (false, false) => '-',
        });
        s.push(if self.other_r { 'r' } else { '-' });
        s.push(if self.other_w { 'w' } else { '-' });
        s.push(match (self.other_x, self.sticky) {
            (true, true) => 't',
            (false, true) => 'T',
            (true, false) => 'x',
            (false, false) => '-',
        });
        s
    }

    /// Returns the symbolic `chmod` expression (e.g. `"u=rwx,g=rx,o=rx"`).
    pub fn symbolic_clause(self) -> String {
        let part = |who: char, r: bool, w: bool, x: bool, sp: Option<char>| {
            let mut p = format!("{who}=");
            if r {
                p.push('r');
            }
            if w {
                p.push('w');
            }
            if x {
                p.push('x');
            }
            if let Some(c) = sp {
                p.push(c);
            }
            p
        };
        let u = part(
            'u',
            self.owner_r,
            self.owner_w,
            self.owner_x,
            self.setuid.then_some('s'),
        );
        let g = part(
            'g',
            self.group_r,
            self.group_w,
            self.group_x,
            self.setgid.then_some('s'),
        );
        let o = part(
            'o',
            self.other_r,
            self.other_w,
            self.other_x,
            self.sticky.then_some('t'),
        );
        format!("{u},{g},{o}")
    }

    /// Returns the `chmod <octal> <path>` shell command.
    pub fn command(self, path: &str) -> String {
        let target = if path.trim().is_empty() {
            "file"
        } else {
            path.trim()
        };
        format!("chmod {} {target}", self.octal())
    }
}

/// Parses an octal mode (`755`, `0644`, `4755`, `0o755`) or a 9/10-char `ls -l` string
/// (`rwxr-xr-x`, `-rw-r--r--`, `drwxrwxrwt`).
pub fn parse_chmod(input: &str) -> CoreResult<ChmodMode> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(CoreError::invalid_input("Permission string is empty"));
    }

    let octal_candidate = trimmed
        .strip_prefix("0o")
        .or_else(|| trimmed.strip_prefix("0O"))
        .unwrap_or(trimmed);
    if (3..=4).contains(&octal_candidate.len())
        && octal_candidate.bytes().all(|b| (b'0'..=b'7').contains(&b))
    {
        let bits = u16::from_str_radix(octal_candidate, 8)
            .map_err(|_| CoreError::invalid_input("Invalid octal permission"))?;
        return Ok(ChmodMode::from_bits(bits));
    }

    let sym = if trimmed.len() == 10
        && matches!(
            trimmed.as_bytes()[0],
            b'-' | b'd' | b'l' | b'c' | b'b' | b'p' | b's'
        ) {
        &trimmed[1..]
    } else {
        trimmed
    };

    if sym.len() == 9 && sym.is_ascii() {
        let b = sym.as_bytes();
        let owner_r = parse_flag(b[0], b'r')?;
        let owner_w = parse_flag(b[1], b'w')?;
        let (owner_x, setuid) = parse_exec_special(b[2], b's', b'S')?;
        let group_r = parse_flag(b[3], b'r')?;
        let group_w = parse_flag(b[4], b'w')?;
        let (group_x, setgid) = parse_exec_special(b[5], b's', b'S')?;
        let other_r = parse_flag(b[6], b'r')?;
        let other_w = parse_flag(b[7], b'w')?;
        let (other_x, sticky) = parse_exec_special(b[8], b't', b'T')?;
        return Ok(ChmodMode {
            setuid,
            setgid,
            sticky,
            owner_r,
            owner_w,
            owner_x,
            group_r,
            group_w,
            group_x,
            other_r,
            other_w,
            other_x,
        });
    }

    Err(CoreError::invalid_input(
        "Expected 3–4 digit octal (e.g. 755) or 9-char symbolic mode (e.g. rwxr-xr-x)",
    ))
}

fn parse_flag(ch: u8, expected: u8) -> CoreResult<bool> {
    if ch == expected {
        Ok(true)
    } else if ch == b'-' {
        Ok(false)
    } else {
        Err(CoreError::invalid_input(format!(
            "Unexpected character '{}' in symbolic mode",
            ch as char
        )))
    }
}

fn parse_exec_special(ch: u8, lower: u8, upper: u8) -> CoreResult<(bool, bool)> {
    if ch == b'x' {
        Ok((true, false))
    } else if ch == b'-' {
        Ok((false, false))
    } else if ch == lower {
        Ok((true, true))
    } else if ch == upper {
        Ok((false, true))
    } else {
        Err(CoreError::invalid_input(format!(
            "Unexpected execute character '{}' in symbolic mode",
            ch as char
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_octal_and_symbolic_modes() {
        let m755 = parse_chmod("755").unwrap();
        assert_eq!(m755.octal(), "755");
        assert_eq!(m755.octal_padded(), "0755");
        assert_eq!(m755.symbolic(), "rwxr-xr-x");
        assert_eq!(m755.symbolic_clause(), "u=rwx,g=rx,o=rx");
        assert_eq!(m755.command("script.sh"), "chmod 755 script.sh");

        let from_ls = parse_chmod("-rw-r--r--").unwrap();
        assert_eq!(from_ls.octal(), "644");

        let special = parse_chmod("drwxrwxrwt").unwrap();
        assert_eq!(special.octal(), "1777");
        assert!(special.sticky);

        let suid_no_x = parse_chmod("4644").unwrap();
        assert_eq!(suid_no_x.symbolic(), "rwSr--r--");
        assert_eq!(parse_chmod(&suid_no_x.symbolic()).unwrap(), suid_no_x);
    }

    #[test]
    fn rejects_invalid_inputs() {
        assert!(parse_chmod("888").is_err());
        assert!(parse_chmod("rwxrwx").is_err());
        assert!(parse_chmod("").is_err());
    }
}
