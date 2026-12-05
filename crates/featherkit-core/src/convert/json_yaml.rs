//! Bidirectional JSON <-> YAML conversion preserving key ordering.

use crate::format::json::{JsonIndent, parse_json, serialize_value};
use crate::{CoreError, CoreResult};

/// Converts a JSON string into YAML while preserving object key order.
pub fn json_to_yaml(input: &str) -> CoreResult<String> {
    if input.trim().is_empty() {
        return Ok(String::new());
    }
    let value = parse_json(input)?;
    serde_yaml_ng::to_string(&value).map_err(|err| {
        let loc = err.location();
        CoreError::parse(
            err.to_string(),
            loc.as_ref().map(|l| l.line()),
            loc.as_ref().map(|l| l.column()),
        )
    })
}

/// Converts a YAML string into formatted JSON.
pub fn yaml_to_json(input: &str, indent: JsonIndent) -> CoreResult<String> {
    if input.trim().is_empty() {
        return Ok(String::new());
    }
    let value: serde_json::Value = serde_yaml_ng::from_str(input).map_err(|err| {
        let loc = err.location();
        CoreError::parse(
            err.to_string(),
            loc.as_ref().map(|l| l.line()),
            loc.as_ref().map(|l| l.column()),
        )
    })?;
    serialize_value(&value, indent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_preserves_order() {
        let json = "{\n  \"z\": 1,\n  \"a\": [\n    \"hello\",\n    \"世界\"\n  ]\n}";
        let yaml = json_to_yaml(json).unwrap();
        assert!(yaml.find("z:").unwrap() < yaml.find("a:").unwrap());
        let back = yaml_to_json(&yaml, JsonIndent::TwoSpaces).unwrap();
        assert_eq!(back, json);
    }

    #[test]
    fn empty_and_invalid_inputs() {
        assert_eq!(json_to_yaml("  ").unwrap(), "");
        assert_eq!(yaml_to_json("  ", JsonIndent::TwoSpaces).unwrap(), "");
        assert!(yaml_to_json("a: [1, 2\nb: 3", JsonIndent::TwoSpaces).is_err());
    }
}
