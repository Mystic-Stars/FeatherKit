//! Unified error type for `featherkit-core`.

use std::fmt;

/// Result alias using [`CoreError`].
pub type CoreResult<T> = Result<T, CoreError>;

/// Error returned by pure-logic operations in `featherkit-core`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreError {
    /// Invalid user input with an explanatory message.
    InvalidInput(String),
    /// Parse error with optional 1-based line and column coordinates.
    Parse {
        /// Human-readable error details.
        message: String,
        /// 1-based line number, if available.
        line: Option<usize>,
        /// 1-based column number, if available.
        column: Option<usize>,
    },
    /// Invalid or unsupported configuration/options.
    InvalidOption(String),
    /// Feature or algorithm not supported.
    Unsupported(String),
    /// Filesystem or stream I/O failure.
    Io(String),
}

impl CoreError {
    /// Creates an [`CoreError::InvalidInput`] error.
    pub fn invalid_input(msg: impl Into<String>) -> Self {
        Self::InvalidInput(msg.into())
    }

    /// Creates a [`CoreError::Parse`] error.
    pub fn parse(msg: impl Into<String>, line: Option<usize>, column: Option<usize>) -> Self {
        Self::Parse {
            message: msg.into(),
            line,
            column,
        }
    }

    /// Creates an [`CoreError::InvalidOption`] error.
    pub fn invalid_option(msg: impl Into<String>) -> Self {
        Self::InvalidOption(msg.into())
    }

    /// Creates an [`CoreError::Unsupported`] error.
    pub fn unsupported(msg: impl Into<String>) -> Self {
        Self::Unsupported(msg.into())
    }
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(msg) => write!(f, "{msg}"),
            Self::Parse {
                message,
                line: Some(line),
                column: Some(col),
            } => write!(f, "Line {line}, Column {col}: {message}"),
            Self::Parse {
                message,
                line: Some(line),
                column: None,
            } => write!(f, "Line {line}: {message}"),
            Self::Parse { message, .. } => write!(f, "{message}"),
            Self::InvalidOption(msg) => write!(f, "{msg}"),
            Self::Unsupported(msg) => write!(f, "{msg}"),
            Self::Io(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for CoreError {}

impl From<std::io::Error> for CoreError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_formats_coordinates() {
        let e = CoreError::parse("unexpected token", Some(3), Some(12));
        assert_eq!(e.to_string(), "Line 3, Column 12: unexpected token");

        let e2 = CoreError::parse("bad syntax", Some(5), None);
        assert_eq!(e2.to_string(), "Line 5: bad syntax");

        let e3 = CoreError::invalid_input("empty");
        assert_eq!(e3.to_string(), "empty");
    }
}
