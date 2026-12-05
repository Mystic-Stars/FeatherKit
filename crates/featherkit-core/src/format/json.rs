//! JSON validation, formatting, minification, key sorting, and tree model building.

use serde::Serialize;
use serde_json::ser::{PrettyFormatter, Serializer};
use serde_json::{Map, Value};

use crate::{CoreError, CoreResult};

/// Indentation style for formatted JSON output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum JsonIndent {
    #[default]
    TwoSpaces,
    FourSpaces,
    Tab,
    Minify,
}

/// Formatting options for [`format_json`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct JsonOptions {
    pub indent: JsonIndent,
    pub sort_keys: bool,
}

/// Node type tag for JSON tree view icons and styling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsonNodeKind {
    Object,
    Array,
    String,
    Number,
    Bool,
    Null,
}

/// Prebuilt JSON tree node rendered by CPUI `ui.tree`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonTreeNode {
    pub id: usize,
    pub path: String,
    pub label: String,
    pub value_json: String,
    pub kind: JsonNodeKind,
    pub children: Vec<JsonTreeNode>,
}

/// Filters `root` by a case-insensitive substring query against labels and JSONPaths,
/// keeping every matching node along with its ancestor path.
pub fn filter_json_tree(root: &JsonTreeNode, query: &str) -> Option<JsonTreeNode> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Some(root.clone());
    }
    filter_node(root, &q)
}

fn filter_node(node: &JsonTreeNode, q: &str) -> Option<JsonTreeNode> {
    let self_matches =
        node.label.to_lowercase().contains(q) || node.path.to_lowercase().contains(q);
    if self_matches {
        return Some(node.clone());
    }
    let kept_children: Vec<JsonTreeNode> = node
        .children
        .iter()
        .filter_map(|child| filter_node(child, q))
        .collect();
    if kept_children.is_empty() {
        None
    } else {
        Some(JsonTreeNode {
            id: node.id,
            path: node.path.clone(),
            label: node.label.clone(),
            value_json: node.value_json.clone(),
            kind: node.kind,
            children: kept_children,
        })
    }
}

/// Formats an object property segment as RFC 9535 JSONPath (`.key` or `['key']`).
fn append_jsonpath_key(base: &str, key: &str) -> String {
    let mut chars = key.chars();
    let simple = chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_');
    if simple {
        format!("{base}.{key}")
    } else {
        let escaped = key.replace('\\', "\\\\").replace('\'', "\\'");
        format!("{base}['{escaped}']")
    }
}

/// Parses a JSON string and returns a [`CoreError::Parse`] with line/column on error.
pub fn parse_json(input: &str) -> CoreResult<Value> {
    serde_json::from_str(input)
        .map_err(|err| CoreError::parse(err.to_string(), Some(err.line()), Some(err.column())))
}

/// Formats or minifies JSON according to `opts`. Returns empty string for whitespace-only input.
pub fn format_json(input: &str, opts: JsonOptions) -> CoreResult<String> {
    if input.trim().is_empty() {
        return Ok(String::new());
    }
    let mut value = parse_json(input)?;
    if opts.sort_keys {
        value = sort_value_keys(value);
    }
    serialize_value(&value, opts.indent)
}

/// Serializes an already-parsed JSON [`Value`] with the requested indentation.
pub fn serialize_value(value: &Value, indent: JsonIndent) -> CoreResult<String> {
    match indent {
        JsonIndent::Minify => {
            serde_json::to_string(value).map_err(|e| CoreError::invalid_input(e.to_string()))
        }
        JsonIndent::TwoSpaces | JsonIndent::FourSpaces | JsonIndent::Tab => {
            let indent_bytes: &[u8] = match indent {
                JsonIndent::TwoSpaces => b"  ",
                JsonIndent::FourSpaces => b"    ",
                JsonIndent::Tab => b"\t",
                JsonIndent::Minify => unreachable!(),
            };
            let mut buf = Vec::new();
            let formatter = PrettyFormatter::with_indent(indent_bytes);
            let mut ser = Serializer::with_formatter(&mut buf, formatter);
            value
                .serialize(&mut ser)
                .map_err(|e| CoreError::invalid_input(e.to_string()))?;
            String::from_utf8(buf).map_err(|e| CoreError::invalid_input(e.to_string()))
        }
    }
}

/// Recursively sorts all object keys alphabetically.
pub fn sort_value_keys(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut entries: Vec<(String, Value)> = map
                .into_iter()
                .map(|(k, v)| (k, sort_value_keys(v)))
                .collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            let mut sorted = Map::with_capacity(entries.len());
            for (k, v) in entries {
                sorted.insert(k, v);
            }
            Value::Object(sorted)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(sort_value_keys).collect()),
        other => other,
    }
}

/// Builds a tree representation capped at `max_nodes`. Returns `(root, truncated)`.
pub fn build_json_tree(value: &Value, max_nodes: usize) -> (JsonTreeNode, bool) {
    let mut counter = 0usize;
    let mut truncated = false;
    let root = build_node(value, None, "$", &mut counter, max_nodes, &mut truncated);
    (root, truncated)
}

fn build_node(
    value: &Value,
    key: Option<&str>,
    path: &str,
    counter: &mut usize,
    max_nodes: usize,
    truncated: &mut bool,
) -> JsonTreeNode {
    let id = *counter;
    *counter += 1;

    let prefix = match key {
        Some(k) => format!("{k}: "),
        None => String::new(),
    };

    let value_json = serde_json::to_string_pretty(value).unwrap_or_default();

    match value {
        Value::Object(map) => {
            let label = format!("{prefix}{{}} ({})", map.len());
            let mut children = Vec::new();
            for (k, v) in map {
                if *counter >= max_nodes {
                    *truncated = true;
                    break;
                }
                let child_path = append_jsonpath_key(path, k);
                children.push(build_node(
                    v,
                    Some(k),
                    &child_path,
                    counter,
                    max_nodes,
                    truncated,
                ));
            }
            JsonTreeNode {
                id,
                path: path.to_owned(),
                label,
                value_json,
                kind: JsonNodeKind::Object,
                children,
            }
        }
        Value::Array(items) => {
            let label = format!("{prefix}[] ({})", items.len());
            let mut children = Vec::new();
            for (idx, v) in items.iter().enumerate() {
                if *counter >= max_nodes {
                    *truncated = true;
                    break;
                }
                let key_str = format!("[{idx}]");
                let child_path = format!("{path}[{idx}]");
                children.push(build_node(
                    v,
                    Some(&key_str),
                    &child_path,
                    counter,
                    max_nodes,
                    truncated,
                ));
            }
            JsonTreeNode {
                id,
                path: path.to_owned(),
                label,
                value_json,
                kind: JsonNodeKind::Array,
                children,
            }
        }
        Value::String(s) => {
            let preview = if s.chars().count() > 80 {
                let head: String = s.chars().take(80).collect();
                format!("\"{head}…\"")
            } else {
                format!("\"{s}\"")
            };
            JsonTreeNode {
                id,
                path: path.to_owned(),
                label: format!("{prefix}{preview}"),
                value_json,
                kind: JsonNodeKind::String,
                children: Vec::new(),
            }
        }
        Value::Number(n) => JsonTreeNode {
            id,
            path: path.to_owned(),
            label: format!("{prefix}{n}"),
            value_json,
            kind: JsonNodeKind::Number,
            children: Vec::new(),
        },
        Value::Bool(b) => JsonTreeNode {
            id,
            path: path.to_owned(),
            label: format!("{prefix}{b}"),
            value_json,
            kind: JsonNodeKind::Bool,
            children: Vec::new(),
        },
        Value::Null => JsonTreeNode {
            id,
            path: path.to_owned(),
            label: format!("{prefix}null"),
            value_json,
            kind: JsonNodeKind::Null,
            children: Vec::new(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_indent_and_sort_keys() {
        let input = r#"{"b":1,"a":[true,null,"你好"]}"#;
        let out = format_json(
            input,
            JsonOptions {
                indent: JsonIndent::TwoSpaces,
                sort_keys: true,
            },
        )
        .unwrap();
        let pos_a = out.find("\"a\"").unwrap();
        let pos_b = out.find("\"b\"").unwrap();
        assert!(pos_a < pos_b);

        let mini = format_json(
            input,
            JsonOptions {
                indent: JsonIndent::Minify,
                sort_keys: false,
            },
        )
        .unwrap();
        assert_eq!(mini, input);
    }

    #[test]
    fn invalid_json_reports_line_and_column() {
        let err = format_json("{\n  \"a\": \n}", JsonOptions::default()).unwrap_err();
        match err {
            CoreError::Parse { line, column, .. } => {
                assert_eq!(line, Some(3));
                assert!(column.is_some());
            }
            other => panic!("expected Parse error, got {other:?}"),
        }
    }

    #[test]
    fn tree_respects_node_limit() {
        let val = serde_json::json!({"a": [1, 2, 3, 4, 5]});
        let (root, truncated) = build_json_tree(&val, 4);
        assert!(truncated);
        assert_eq!(root.kind, JsonNodeKind::Object);
    }

    #[test]
    fn tree_formats_special_jsonpath_and_filters() {
        let val = serde_json::json!({"user-info": {"name": "Ada", "age": 30}, "other": 1});
        let (root, _) = build_json_tree(&val, 100);
        assert_eq!(root.children[0].path, "$['user-info']");
        assert_eq!(root.children[0].children[0].path, "$['user-info'].name");
        assert_eq!(root.children[0].children[0].value_json, "\"Ada\"");

        let filtered = filter_json_tree(&root, "ada").unwrap();
        assert_eq!(filtered.children.len(), 1);
        assert_eq!(filtered.children[0].children.len(), 1);
        assert!(filter_json_tree(&root, "nonexistent-xyz").is_none());
    }
}
