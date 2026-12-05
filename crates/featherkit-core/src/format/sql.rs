//! SQL query formatting via `sqlformat`.

use sqlformat::{FormatOptions, Indent, QueryParams};

/// Indentation style for SQL formatting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SqlIndent {
    #[default]
    TwoSpaces,
    FourSpaces,
    Tab,
}

/// Configuration for [`format_sql`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SqlOptions {
    pub indent: SqlIndent,
    pub uppercase_keywords: bool,
    pub lines_between_queries: u8,
}

impl Default for SqlOptions {
    fn default() -> Self {
        Self {
            indent: SqlIndent::TwoSpaces,
            uppercase_keywords: true,
            lines_between_queries: 1,
        }
    }
}

/// Formats SQL text using `opts`.
pub fn format_sql(input: &str, opts: SqlOptions) -> String {
    if input.trim().is_empty() {
        return String::new();
    }
    let indent = match opts.indent {
        SqlIndent::TwoSpaces => Indent::Spaces(2),
        SqlIndent::FourSpaces => Indent::Spaces(4),
        SqlIndent::Tab => Indent::Tabs,
    };
    let options = FormatOptions {
        indent,
        uppercase: Some(opts.uppercase_keywords),
        lines_between_queries: opts.lines_between_queries,
        ..FormatOptions::default()
    };
    sqlformat::format(input, &QueryParams::None, &options)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_select_and_uppercases_keywords() {
        let out = format_sql(
            "select id, name from users where active = 1 order by id desc;",
            SqlOptions::default(),
        );
        assert!(out.contains("SELECT"));
        assert!(out.contains("FROM"));
        assert!(out.contains("WHERE"));
    }

    #[test]
    fn empty_sql_returns_empty() {
        assert_eq!(format_sql("   ", SqlOptions::default()), "");
    }
}
