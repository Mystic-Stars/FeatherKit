//! JSON to typed code generator (TypeScript, Rust, Go, Python) with structural merging.

use heck::{ToPascalCase, ToSnakeCase};
use serde_json::Value;

use crate::format::json::parse_json;
use crate::{CoreError, CoreResult};

/// Target language for code generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CodeLanguage {
    #[default]
    TypeScript,
    Rust,
    Go,
    Python,
}

/// Code generation options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonToCodeOptions {
    pub language: CodeLanguage,
    pub root_name: String,
    pub all_optional: bool,
}

impl Default for JsonToCodeOptions {
    fn default() -> Self {
        Self {
            language: CodeLanguage::TypeScript,
            root_name: "Root".to_owned(),
            all_optional: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Schema {
    Any,
    Null,
    Bool,
    Int,
    Float,
    Str,
    Array(Box<Schema>),
    Object(Vec<FieldSchema>),
    Nullable(Box<Schema>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FieldSchema {
    json_name: String,
    ty: Schema,
    optional: bool,
}

#[derive(Debug, Clone)]
struct TypeDef {
    name: String,
    fields: Vec<FieldSchema>,
}

/// Generates typed data model declarations for `input` JSON according to `opts`.
pub fn generate_code(input: &str, opts: &JsonToCodeOptions) -> CoreResult<String> {
    if input.trim().is_empty() {
        return Ok(String::new());
    }
    let value = parse_json(input)?;
    let root = sanitize_type_name(if opts.root_name.trim().is_empty() {
        "Root"
    } else {
        opts.root_name.trim()
    });

    let schema = infer_schema(&value);
    let mut defs: Vec<TypeDef> = Vec::new();
    let root_expr = collect_defs(&root, &schema, opts.all_optional, &mut defs);

    let out = match opts.language {
        CodeLanguage::TypeScript => render_typescript(&root, &root_expr, &defs),
        CodeLanguage::Rust => render_rust(&root, &root_expr, &defs),
        CodeLanguage::Go => render_go(&root, &root_expr, &defs),
        CodeLanguage::Python => render_python(&root, &root_expr, &defs),
    };
    if out.is_empty() {
        return Err(CoreError::invalid_input(
            "Unable to infer types from JSON input",
        ));
    }
    Ok(out)
}

fn infer_schema(value: &Value) -> Schema {
    match value {
        Value::Null => Schema::Null,
        Value::Bool(_) => Schema::Bool,
        Value::Number(n) => {
            if n.is_i64() || n.is_u64() {
                Schema::Int
            } else {
                Schema::Float
            }
        }
        Value::String(_) => Schema::Str,
        Value::Array(items) => {
            if items.is_empty() {
                Schema::Array(Box::new(Schema::Any))
            } else {
                let mut merged = infer_schema(&items[0]);
                for item in &items[1..] {
                    merged = merge_schema(merged, infer_schema(item));
                }
                Schema::Array(Box::new(merged))
            }
        }
        Value::Object(map) => {
            let fields = map
                .iter()
                .map(|(k, v)| FieldSchema {
                    json_name: k.clone(),
                    ty: infer_schema(v),
                    optional: false,
                })
                .collect();
            Schema::Object(fields)
        }
    }
}

fn merge_schema(a: Schema, b: Schema) -> Schema {
    if a == b {
        return a;
    }
    match (a, b) {
        (Schema::Any, other) | (other, Schema::Any) => other,
        (Schema::Null, Schema::Nullable(inner)) | (Schema::Nullable(inner), Schema::Null) => {
            Schema::Nullable(inner)
        }
        (Schema::Null, other) | (other, Schema::Null) => Schema::Nullable(Box::new(other)),
        (Schema::Nullable(x), Schema::Nullable(y)) => {
            Schema::Nullable(Box::new(merge_schema(*x, *y)))
        }
        (Schema::Nullable(x), other) | (other, Schema::Nullable(x)) => {
            Schema::Nullable(Box::new(merge_schema(*x, other)))
        }
        (Schema::Int, Schema::Float) | (Schema::Float, Schema::Int) => Schema::Float,
        (Schema::Array(x), Schema::Array(y)) => Schema::Array(Box::new(merge_schema(*x, *y))),
        (Schema::Object(mut fa), Schema::Object(fb)) => {
            for field in &mut fa {
                if !fb.iter().any(|f| f.json_name == field.json_name) {
                    field.optional = true;
                }
            }
            for f2 in fb {
                if let Some(existing) = fa.iter_mut().find(|f| f.json_name == f2.json_name) {
                    existing.ty = merge_schema(existing.ty.clone(), f2.ty);
                    existing.optional |= f2.optional;
                } else {
                    fa.push(FieldSchema {
                        json_name: f2.json_name,
                        ty: f2.ty,
                        optional: true,
                    });
                }
            }
            Schema::Object(fa)
        }
        _ => Schema::Any,
    }
}

#[derive(Debug, Clone)]
enum TypeRef {
    Named(String),
    Primitive(Schema),
    List(Box<TypeRef>),
    Nullable(Box<TypeRef>),
}

fn collect_defs(
    hint: &str,
    schema: &Schema,
    all_optional: bool,
    defs: &mut Vec<TypeDef>,
) -> TypeRef {
    match schema {
        Schema::Object(fields) => {
            let name = unique_type_name(hint, defs);
            // Reserve slot to keep root before children in output order.
            let slot = defs.len();
            defs.push(TypeDef {
                name: name.clone(),
                fields: Vec::new(),
            });
            let mut resolved = Vec::with_capacity(fields.len());
            for f in fields {
                let child_hint = sanitize_type_name(&f.json_name);
                let _ = collect_defs(&child_hint, &f.ty, all_optional, defs);
                resolved.push(FieldSchema {
                    json_name: f.json_name.clone(),
                    ty: f.ty.clone(),
                    optional: f.optional || all_optional,
                });
            }
            // Re-collect with concrete named mapping on a clean pass per field:
            defs[slot].fields = resolved;
            TypeRef::Named(name)
        }
        Schema::Array(inner) => {
            let item_hint = singularize(hint);
            TypeRef::List(Box::new(collect_defs(
                &item_hint,
                inner,
                all_optional,
                defs,
            )))
        }
        Schema::Nullable(inner) => {
            TypeRef::Nullable(Box::new(collect_defs(hint, inner, all_optional, defs)))
        }
        prim => TypeRef::Primitive(prim.clone()),
    }
}

fn find_def_name(hint: &str, fields: &[FieldSchema], defs: &[TypeDef]) -> String {
    let preferred = sanitize_type_name(hint);
    let keys: Vec<&str> = fields.iter().map(|f| f.json_name.as_str()).collect();
    if let Some(found) = defs.iter().find(|d| {
        d.name == preferred
            && d.fields.len() == keys.len()
            && d.fields.iter().zip(&keys).all(|(a, b)| a.json_name == *b)
    }) {
        return found.name.clone();
    }
    if let Some(found) = defs.iter().find(|d| {
        d.fields.len() == keys.len() && d.fields.iter().zip(&keys).all(|(a, b)| a.json_name == *b)
    }) {
        return found.name.clone();
    }
    preferred
}

fn unique_type_name(hint: &str, defs: &[TypeDef]) -> String {
    let base = sanitize_type_name(hint);
    if !defs.iter().any(|d| d.name == base) {
        return base;
    }
    let mut n = 2usize;
    loop {
        let candidate = format!("{base}{n}");
        if !defs.iter().any(|d| d.name == candidate) {
            return candidate;
        }
        n += 1;
    }
}

fn sanitize_type_name(raw: &str) -> String {
    let mut pascal = raw.to_pascal_case();
    if pascal.is_empty() {
        pascal = "Item".to_owned();
    }
    if pascal.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        pascal.insert(0, 'T');
    }
    pascal
}

fn singularize(name: &str) -> String {
    let s = sanitize_type_name(name);
    if s.ends_with("ies") && s.len() > 3 {
        format!("{}y", &s[..s.len() - 3])
    } else if s.ends_with('s') && !s.ends_with("ss") && s.len() > 2 {
        s[..s.len() - 1].to_owned()
    } else {
        format!("{s}Item")
    }
}

fn render_typescript(root: &str, root_ref: &TypeRef, defs: &[TypeDef]) -> String {
    let mut blocks = Vec::new();
    if !matches!(root_ref, TypeRef::Named(n) if n == root) {
        blocks.push(format!("export type {root} = {};", ts_ref(root_ref)));
    }
    for def in defs {
        let mut lines = vec![format!("export interface {} {{", def.name)];
        for f in &def.fields {
            let key = if is_ts_ident(&f.json_name) {
                f.json_name.clone()
            } else {
                format!("{:?}", f.json_name)
            };
            let opt = if f.optional { "?" } else { "" };
            let ty = ts_schema(&f.json_name, &f.ty, defs);
            lines.push(format!("  {key}{opt}: {ty};"));
        }
        lines.push("}".to_owned());
        blocks.push(lines.join("\n"));
    }
    blocks.join("\n\n")
}

fn ts_ref(r: &TypeRef) -> String {
    match r {
        TypeRef::Named(n) => n.clone(),
        TypeRef::List(inner) => format!("{}[]", ts_ref(inner)),
        TypeRef::Nullable(inner) => format!("{} | null", ts_ref(inner)),
        TypeRef::Primitive(s) => ts_schema("Item", s, &[]),
    }
}

fn ts_schema(hint: &str, schema: &Schema, defs: &[TypeDef]) -> String {
    match schema {
        Schema::Any => "unknown".to_owned(),
        Schema::Null => "null".to_owned(),
        Schema::Bool => "boolean".to_owned(),
        Schema::Int | Schema::Float => "number".to_owned(),
        Schema::Str => "string".to_owned(),
        Schema::Array(inner) => {
            let elem = ts_schema(&singularize(hint), inner, defs);
            if elem.contains(" | ") {
                format!("({elem})[]")
            } else {
                format!("{elem}[]")
            }
        }
        Schema::Nullable(inner) => format!("{} | null", ts_schema(hint, inner, defs)),
        Schema::Object(fields) => find_def_name(hint, fields, defs),
    }
}

fn render_rust(root: &str, root_ref: &TypeRef, defs: &[TypeDef]) -> String {
    let mut blocks = vec!["use serde::{Deserialize, Serialize};".to_owned()];
    if !matches!(root_ref, TypeRef::Named(n) if n == root) {
        blocks.push(format!("pub type {root} = {};", rust_ref(root_ref)));
    }
    for def in defs {
        let mut lines = vec![
            "#[derive(Debug, Clone, Serialize, Deserialize)]".to_owned(),
            format!("pub struct {} {{", def.name),
        ];
        for f in &def.fields {
            let field_ident = rust_field_ident(&f.json_name);
            let bare_ident = field_ident.trim_start_matches("r#");
            if bare_ident != f.json_name {
                lines.push(format!("    #[serde(rename = {:?})]", f.json_name));
            }
            let base = rust_schema(&f.json_name, &f.ty, defs);
            let ty = if f.optional && !base.starts_with("Option<") {
                format!("Option<{base}>")
            } else {
                base
            };
            lines.push(format!("    pub {field_ident}: {ty},"));
        }
        lines.push("}".to_owned());
        blocks.push(lines.join("\n"));
    }
    blocks.join("\n\n")
}

fn rust_ref(r: &TypeRef) -> String {
    match r {
        TypeRef::Named(n) => n.clone(),
        TypeRef::List(inner) => format!("Vec<{}>", rust_ref(inner)),
        TypeRef::Nullable(inner) => format!("Option<{}>", rust_ref(inner)),
        TypeRef::Primitive(s) => rust_schema("Item", s, &[]),
    }
}

fn rust_schema(hint: &str, schema: &Schema, defs: &[TypeDef]) -> String {
    match schema {
        Schema::Any => "serde_json::Value".to_owned(),
        Schema::Null => "Option<serde_json::Value>".to_owned(),
        Schema::Bool => "bool".to_owned(),
        Schema::Int => "i64".to_owned(),
        Schema::Float => "f64".to_owned(),
        Schema::Str => "String".to_owned(),
        Schema::Array(inner) => format!("Vec<{}>", rust_schema(&singularize(hint), inner, defs)),
        Schema::Nullable(inner) => {
            let t = rust_schema(hint, inner, defs);
            if t.starts_with("Option<") {
                t
            } else {
                format!("Option<{t}>")
            }
        }
        Schema::Object(fields) => find_def_name(hint, fields, defs),
    }
}

fn render_go(root: &str, root_ref: &TypeRef, defs: &[TypeDef]) -> String {
    let mut blocks = Vec::new();
    if !matches!(root_ref, TypeRef::Named(n) if n == root) {
        blocks.push(format!("type {root} {}", go_ref(root_ref)));
    }
    for def in defs {
        let mut lines = vec![format!("type {} struct {{", def.name)];
        for f in &def.fields {
            let field_name = sanitize_type_name(&f.json_name);
            let base = go_schema(&f.json_name, &f.ty, defs);
            let ty =
                if f.optional && !base.starts_with('*') && !base.starts_with("[]") && base != "any"
                {
                    format!("*{base}")
                } else {
                    base
                };
            let omitempty = if f.optional { ",omitempty" } else { "" };
            lines.push(format!(
                "\t{field_name} {ty} `json:\"{}{omitempty}\"`",
                f.json_name
            ));
        }
        lines.push("}".to_owned());
        blocks.push(lines.join("\n"));
    }
    blocks.join("\n\n")
}

fn go_ref(r: &TypeRef) -> String {
    match r {
        TypeRef::Named(n) => n.clone(),
        TypeRef::List(inner) => format!("[]{}", go_ref(inner)),
        TypeRef::Nullable(inner) => format!("*{}", go_ref(inner)),
        TypeRef::Primitive(s) => go_schema("Item", s, &[]),
    }
}

fn go_schema(hint: &str, schema: &Schema, defs: &[TypeDef]) -> String {
    match schema {
        Schema::Any | Schema::Null => "any".to_owned(),
        Schema::Bool => "bool".to_owned(),
        Schema::Int => "int64".to_owned(),
        Schema::Float => "float64".to_owned(),
        Schema::Str => "string".to_owned(),
        Schema::Array(inner) => format!("[]{}", go_schema(&singularize(hint), inner, defs)),
        Schema::Nullable(inner) => {
            let t = go_schema(hint, inner, defs);
            if t == "any" || t.starts_with('*') || t.starts_with("[]") {
                t
            } else {
                format!("*{t}")
            }
        }
        Schema::Object(fields) => find_def_name(hint, fields, defs),
    }
}

fn render_python(root: &str, root_ref: &TypeRef, defs: &[TypeDef]) -> String {
    let mut blocks =
        vec!["from dataclasses import dataclass\nfrom typing import Any, Optional".to_owned()];
    // Python requires referenced dataclasses to be declared before use (reverse defs).
    for def in defs.iter().rev() {
        let mut lines = vec!["@dataclass".to_owned(), format!("class {}:", def.name)];
        if def.fields.is_empty() {
            lines.push("    pass".to_owned());
        } else {
            let mut required_lines = Vec::new();
            let mut optional_lines = Vec::new();
            for f in &def.fields {
                let name = python_field_ident(&f.json_name);
                let base = py_schema(&f.json_name, &f.ty, defs);
                if f.optional {
                    let ty = if base.starts_with("Optional[") {
                        base
                    } else {
                        format!("Optional[{base}]")
                    };
                    optional_lines.push(format!("    {name}: {ty} = None"));
                } else {
                    required_lines.push(format!("    {name}: {base}"));
                }
            }
            lines.extend(required_lines);
            lines.extend(optional_lines);
        }
        blocks.push(lines.join("\n"));
    }
    if !matches!(root_ref, TypeRef::Named(n) if n == root) {
        blocks.push(format!("{root} = {}", py_ref(root_ref)));
    }
    blocks.join("\n\n")
}

fn py_ref(r: &TypeRef) -> String {
    match r {
        TypeRef::Named(n) => n.clone(),
        TypeRef::List(inner) => format!("list[{}]", py_ref(inner)),
        TypeRef::Nullable(inner) => format!("Optional[{}]", py_ref(inner)),
        TypeRef::Primitive(s) => py_schema("Item", s, &[]),
    }
}

fn py_schema(hint: &str, schema: &Schema, defs: &[TypeDef]) -> String {
    match schema {
        Schema::Any | Schema::Null => "Any".to_owned(),
        Schema::Bool => "bool".to_owned(),
        Schema::Int => "int".to_owned(),
        Schema::Float => "float".to_owned(),
        Schema::Str => "str".to_owned(),
        Schema::Array(inner) => format!("list[{}]", py_schema(&singularize(hint), inner, defs)),
        Schema::Nullable(inner) => {
            let t = py_schema(hint, inner, defs);
            if t == "Any" || t.starts_with("Optional[") {
                t
            } else {
                format!("Optional[{t}]")
            }
        }
        Schema::Object(fields) => find_def_name(hint, fields, defs),
    }
}

fn is_ts_ident(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_' || first == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

fn rust_field_ident(raw: &str) -> String {
    let mut s = raw.to_snake_case();
    if s.is_empty() {
        return "field".to_owned();
    }
    if s.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        s.insert_str(0, "f_");
    }
    const KEYWORDS: &[&str] = &[
        "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn",
        "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
        "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe",
        "use", "where", "while", "async", "await", "dyn",
    ];
    if KEYWORDS.contains(&s.as_str()) {
        format!("r#{s}")
    } else {
        s
    }
}

fn python_field_ident(raw: &str) -> String {
    let mut s = raw.to_snake_case();
    if s.is_empty() {
        return "field".to_owned();
    }
    if s.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        s.insert_str(0, "f_");
    }
    const KEYWORDS: &[&str] = &[
        "class", "def", "from", "global", "import", "in", "is", "lambda", "none", "pass", "return",
        "type", "with", "yield", "async", "await", "for", "if", "else",
    ];
    if KEYWORDS.contains(&s.as_str()) {
        s.push('_');
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
        "userId": 1,
        "type": "admin",
        "score": 9.5,
        "tags": ["rust", "cpui"],
        "items": [
            {"id": 1, "price": 10},
            {"id": 2, "price": 12.5, "note": "sale"}
        ]
    }"#;

    #[test]
    fn generates_typescript_rust_go_and_python() {
        for (lang, needle) in [
            (CodeLanguage::TypeScript, "export interface User"),
            (CodeLanguage::Rust, "pub struct User"),
            (CodeLanguage::Go, "type User struct"),
            (CodeLanguage::Python, "class User:"),
        ] {
            let code = generate_code(
                SAMPLE,
                &JsonToCodeOptions {
                    language: lang,
                    root_name: "User".to_owned(),
                    all_optional: false,
                },
            )
            .unwrap();
            assert!(code.contains(needle), "missing {needle} in:\n{code}");
        }

        // Verify optional field merging and int+float -> float promotion in Rust output.
        let rs = generate_code(
            SAMPLE,
            &JsonToCodeOptions {
                language: CodeLanguage::Rust,
                root_name: "User".to_owned(),
                all_optional: false,
            },
        )
        .unwrap();
        assert!(rs.contains("pub r#type: String"));
        assert!(rs.contains("pub price: f64"));
        assert!(rs.contains("pub note: Option<String>"));
    }

    #[test]
    fn handles_empty_and_invalid_json() {
        assert_eq!(
            generate_code("  ", &JsonToCodeOptions::default()).unwrap(),
            ""
        );
        assert!(generate_code("{bad", &JsonToCodeOptions::default()).is_err());
    }
}
