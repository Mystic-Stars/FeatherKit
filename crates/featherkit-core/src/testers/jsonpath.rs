//! RFC 9535 JSONPath query evaluator.

use serde_json::Value;
use serde_json_path::JsonPath;

use crate::format::json::{JsonIndent, parse_json, serialize_value};
use crate::{CoreError, CoreResult};

/// Outcome of a JSONPath evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonPathOutput {
    pub match_count: usize,
    pub formatted_json: String,
}

/// Evaluates an RFC 9535 JSONPath `query` against a JSON document string.
pub fn query_jsonpath(json_input: &str, query: &str) -> CoreResult<JsonPathOutput> {
    if json_input.trim().is_empty() || query.trim().is_empty() {
        return Ok(JsonPathOutput {
            match_count: 0,
            formatted_json: String::new(),
        });
    }

    let doc = parse_json(json_input)?;
    let path = JsonPath::parse(query.trim())
        .map_err(|err| CoreError::invalid_input(format!("Invalid JSONPath: {err}")))?;
    let nodes = path.query(&doc);
    let matches: Vec<Value> = nodes.all().into_iter().cloned().collect();
    let match_count = matches.len();
    let formatted_json = serialize_value(&Value::Array(matches), JsonIndent::TwoSpaces)?;

    Ok(JsonPathOutput {
        match_count,
        formatted_json,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries_rfc9535_jsonpath() {
        let json =
            r#"{"store":{"book":[{"author":"Ada","price":10},{"author":"Bob","price":25}]}}"#;
        let out = query_jsonpath(json, "$.store.book[?@.price > 15].author").unwrap();
        assert_eq!(out.match_count, 1);
        assert!(out.formatted_json.contains("Bob"));
    }

    #[test]
    fn invalid_path_returns_error() {
        assert!(query_jsonpath("{}", "$[[bad").is_err());
    }
}
