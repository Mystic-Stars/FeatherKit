//! RFC 4180 CSV <-> JSON converter and table parser (zero external dependencies).

use serde_json::{Map, Number, Value};

use crate::format::json::{JsonIndent, parse_json, serialize_value};
use crate::{CoreError, CoreResult};

/// Field delimiter supported by the CSV converter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CsvDelimiter {
    #[default]
    Comma,
    Semicolon,
    Tab,
    Pipe,
}

impl CsvDelimiter {
    /// Returns the delimiter character.
    pub const fn as_char(self) -> char {
        match self {
            Self::Comma => ',',
            Self::Semicolon => ';',
            Self::Tab => '\t',
            Self::Pipe => '|',
        }
    }
}

/// Options shared by CSV <-> JSON conversions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CsvOptions {
    pub delimiter: CsvDelimiter,
    pub has_header: bool,
    pub infer_types: bool,
    pub indent: JsonIndent,
}

impl Default for CsvOptions {
    fn default() -> Self {
        Self {
            delimiter: CsvDelimiter::Comma,
            has_header: true,
            infer_types: true,
            indent: JsonIndent::TwoSpaces,
        }
    }
}

/// Parsed tabular preview model for native table rendering.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CsvTable {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// Parses RFC 4180 CSV text into raw rows of string cells.
pub fn parse_csv_rows(input: &str, delimiter: CsvDelimiter) -> CoreResult<Vec<Vec<String>>> {
    let text = input.strip_prefix('\u{feff}').unwrap_or(input);
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }

    let delim = delimiter.as_char();
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();
    let mut line = 1usize;

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                if ch == '\n' {
                    line += 1;
                }
                field.push(ch);
            }
        } else if ch == '"' && field.is_empty() {
            in_quotes = true;
        } else if ch == delim {
            row.push(std::mem::take(&mut field));
        } else if ch == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            row.push(std::mem::take(&mut field));
            rows.push(std::mem::take(&mut row));
            line += 1;
        } else if ch == '\n' {
            row.push(std::mem::take(&mut field));
            rows.push(std::mem::take(&mut row));
            line += 1;
        } else {
            field.push(ch);
        }
    }

    if in_quotes {
        return Err(CoreError::parse(
            "Unterminated quoted CSV field",
            Some(line),
            None,
        ));
    }

    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }

    // Drop trailing completely empty rows created by a final newline.
    while rows.last().is_some_and(|r| r.len() == 1 && r[0].is_empty()) {
        rows.pop();
    }

    Ok(rows)
}

/// Parses CSV text into a [`CsvTable`] suitable for preview rendering.
pub fn parse_csv_table(input: &str, opts: CsvOptions) -> CoreResult<CsvTable> {
    let mut raw = parse_csv_rows(input, opts.delimiter)?;
    if raw.is_empty() {
        return Ok(CsvTable::default());
    }
    let max_cols = raw.iter().map(Vec::len).max().unwrap_or(0);
    let headers = if opts.has_header {
        let mut h = raw.remove(0);
        for idx in h.len()..max_cols {
            h.push(format!("column_{}", idx + 1));
        }
        h
    } else {
        (0..max_cols).map(|i| format!("column_{}", i + 1)).collect()
    };
    for r in &mut raw {
        r.resize(headers.len(), String::new());
    }
    Ok(CsvTable { headers, rows: raw })
}

/// Converts CSV text into formatted JSON (array of objects when `has_header`, else 2D array).
pub fn csv_to_json(input: &str, opts: CsvOptions) -> CoreResult<String> {
    if input.trim().is_empty() {
        return Ok(String::new());
    }
    let rows = parse_csv_rows(input, opts.delimiter)?;
    if rows.is_empty() {
        return Ok("[]".to_owned());
    }

    let value = if opts.has_header {
        let headers = unique_headers(&rows[0]);
        let mut objects = Vec::with_capacity(rows.len().saturating_sub(1));
        for row in rows.iter().skip(1) {
            let mut map = Map::new();
            for (idx, header) in headers.iter().enumerate() {
                let cell = row.get(idx).map(String::as_str).unwrap_or("");
                map.insert(header.clone(), parse_cell(cell, opts.infer_types));
            }
            for (idx, cell) in row.iter().enumerate().skip(headers.len()) {
                map.insert(
                    format!("column_{}", idx + 1),
                    parse_cell(cell, opts.infer_types),
                );
            }
            objects.push(Value::Object(map));
        }
        Value::Array(objects)
    } else {
        let matrix: Vec<Value> = rows
            .into_iter()
            .map(|r| {
                Value::Array(
                    r.into_iter()
                        .map(|c| parse_cell(&c, opts.infer_types))
                        .collect(),
                )
            })
            .collect();
        Value::Array(matrix)
    };

    serialize_value(&value, opts.indent)
}

/// Converts a JSON array of objects or 2D array into RFC 4180 CSV text.
pub fn json_to_csv(input: &str, opts: CsvOptions) -> CoreResult<String> {
    if input.trim().is_empty() {
        return Ok(String::new());
    }
    let value = parse_json(input)?;
    let Value::Array(items) = value else {
        return Err(CoreError::invalid_input(
            "JSON to CSV requires a JSON array of objects or arrays",
        ));
    };
    if items.is_empty() {
        return Ok(String::new());
    }

    let delim = opts.delimiter.as_char();
    let mut lines: Vec<String> = Vec::new();

    if items.iter().all(Value::is_object) {
        let mut headers: Vec<String> = Vec::new();
        for item in &items {
            if let Value::Object(map) = item {
                for key in map.keys() {
                    if !headers.contains(key) {
                        headers.push(key.clone());
                    }
                }
            }
        }
        if opts.has_header {
            lines.push(encode_csv_row(&headers, delim));
        }
        for item in &items {
            if let Value::Object(map) = item {
                let cells: Vec<String> = headers
                    .iter()
                    .map(|h| map.get(h).map(value_to_cell).unwrap_or_default())
                    .collect();
                lines.push(encode_csv_row(&cells, delim));
            }
        }
    } else if items.iter().all(Value::is_array) {
        for item in &items {
            if let Value::Array(arr) = item {
                let cells: Vec<String> = arr.iter().map(value_to_cell).collect();
                lines.push(encode_csv_row(&cells, delim));
            }
        }
    } else {
        return Err(CoreError::invalid_input(
            "JSON array elements must all be objects or all be arrays",
        ));
    }

    Ok(lines.join("\n"))
}

fn unique_headers(raw: &[String]) -> Vec<String> {
    let mut out = Vec::with_capacity(raw.len());
    for (idx, name) in raw.iter().enumerate() {
        let base = if name.trim().is_empty() {
            format!("column_{}", idx + 1)
        } else {
            name.clone()
        };
        if !out.contains(&base) {
            out.push(base);
        } else {
            let mut suffix = 2usize;
            loop {
                let candidate = format!("{base}_{suffix}");
                if !out.contains(&candidate) {
                    out.push(candidate);
                    break;
                }
                suffix += 1;
            }
        }
    }
    out
}

fn parse_cell(raw: &str, infer_types: bool) -> Value {
    if !infer_types {
        return Value::String(raw.to_owned());
    }
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("null") {
        return Value::Null;
    }
    if trimmed == "true" {
        return Value::Bool(true);
    }
    if trimmed == "false" {
        return Value::Bool(false);
    }
    // Preserve leading-zero identifiers like "00123" as strings.
    let has_leading_zero =
        trimmed.len() > 1 && trimmed.starts_with('0') && !trimmed.starts_with("0.");
    if !has_leading_zero {
        if let Ok(n) = trimmed.parse::<i64>() {
            return Value::Number(Number::from(n));
        }
        if let Ok(f) = trimmed.parse::<f64>()
            && let Some(num) = Number::from_f64(f)
        {
            return Value::Number(num);
        }
    }
    Value::String(raw.to_owned())
}

fn value_to_cell(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

fn encode_csv_row(cells: &[String], delim: char) -> String {
    cells
        .iter()
        .map(|cell| {
            let needs_quotes = cell.contains(delim)
                || cell.contains('"')
                || cell.contains('\n')
                || cell.contains('\r');
            if needs_quotes {
                format!("\"{}\"", cell.replace('"', "\"\""))
            } else {
                cell.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(&delim.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_to_json_with_quotes_unicode_and_types() {
        let csv =
            "name,age,active,note\nAlice,30,true,\"hello, \"\"world\"\"\"\n张伟,28,false,007\n";
        let json = csv_to_json(csv, CsvOptions::default()).unwrap();
        let val: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(val[0]["name"], "Alice");
        assert_eq!(val[0]["age"], 30);
        assert_eq!(val[0]["active"], true);
        assert_eq!(val[0]["note"], "hello, \"world\"");
        assert_eq!(val[1]["name"], "张伟");
        assert_eq!(val[1]["note"], "007");
    }

    #[test]
    fn json_to_csv_roundtrip_and_table_preview() {
        let json =
            r#"[{"id":1,"city":"Tokyo","note":"a, b"},{"id":2,"city":"Beijing","extra":"ok"}]"#;
        let csv = json_to_csv(json, CsvOptions::default()).unwrap();
        assert!(csv.contains("id,city,note,extra"));
        assert!(csv.contains("\"a, b\""));

        let table = parse_csv_table(&csv, CsvOptions::default()).unwrap();
        assert_eq!(table.headers, vec!["id", "city", "note", "extra"]);
        assert_eq!(table.rows.len(), 2);
        assert_eq!(table.rows[0][2], "a, b");
        assert_eq!(table.rows[1][3], "ok");
    }

    #[test]
    fn rejects_unclosed_quote_and_invalid_json_shape() {
        assert!(parse_csv_rows("a,b\n\"unclosed,1", CsvDelimiter::Comma).is_err());
        assert!(json_to_csv("{\"a\":1}", CsvOptions::default()).is_err());
    }
}
