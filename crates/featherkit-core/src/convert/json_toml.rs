//! Bidirectional JSON <-> TOML conversion.

use crate::format::json::{JsonIndent, parse_json, serialize_value};
use crate::{CoreError, CoreResult};

/// Converts a JSON object into pretty-printed TOML.
pub fn json_to_toml(input: &str) -> CoreResult<String> {
    if input.trim().is_empty() {
        return Ok(String::new());
    }
    let value = parse_json(input)?;
    if !value.is_object() {
        return Err(CoreError::invalid_input(
            "TOML documents require a JSON object at the top level",
        ));
    }
    toml::to_string_pretty(&value).map_err(|err| CoreError::invalid_input(err.to_string()))
}

/// Converts a TOML document into formatted JSON.
pub fn toml_to_json(input: &str, indent: JsonIndent) -> CoreResult<String> {
    if input.trim().is_empty() {
        return Ok(String::new());
    }
    let value: toml::Value = toml::from_str(input).map_err(|err| {
        let (line, col) = err
            .span()
            .map(|span| byte_offset_to_line_col(input, span.start))
            .map_or((None, None), |(l, c)| (Some(l), Some(c)));
        CoreError::parse(err.message().to_owned(), line, col)
    })?;
    let json_val =
        serde_json::to_value(value).map_err(|err| CoreError::invalid_input(err.to_string()))?;
    serialize_value(&json_val, indent)
}

fn byte_offset_to_line_col(text: &str, offset: usize) -> (usize, usize) {
    let clamped = offset.min(text.len());
    let mut line = 1usize;
    let mut col = 1usize;
    for (idx, ch) in text.char_indices() {
        if idx >= clamped {
            break;
        }
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (line, col)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_json_and_toml() {
        let json = r#"{
  "name": "FeatherKit",
  "version": 2,
  "offline": true,
  "tags": [
    "rust",
    "cpui"
  ],
  "theme": {
    "light": "晴昼"
  }
}"#;
        let toml_out = json_to_toml(json).unwrap();
        assert!(toml_out.contains("name = \"FeatherKit\""));
        assert!(toml_out.contains("[theme]"));

        let back = toml_to_json(&toml_out, JsonIndent::TwoSpaces).unwrap();
        let v1: serde_json::Value = serde_json::from_str(json).unwrap();
        let v2: serde_json::Value = serde_json::from_str(&back).unwrap();
        assert_eq!(v1, v2);
    }

    #[test]
    fn rejects_non_object_and_reports_parse_error() {
        assert!(json_to_toml("[1, 2, 3]").is_err());
        assert_eq!(json_to_toml("   ").unwrap(), "");
        assert_eq!(toml_to_json("   ", JsonIndent::TwoSpaces).unwrap(), "");
        let err = toml_to_json("a = 1\nb = [unclosed", JsonIndent::TwoSpaces).unwrap_err();
        assert!(matches!(err, CoreError::Parse { line: Some(2), .. }));
    }
}
