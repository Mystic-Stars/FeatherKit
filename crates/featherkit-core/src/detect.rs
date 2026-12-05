//! Smart clipboard content detection mapping text to ordered candidate tool keys.

use crate::convert::chmod::parse_chmod;
use crate::convert::cron::{DescribeLang, parse_cron};
use crate::convert::csv_json::{CsvDelimiter, parse_csv_rows};
use crate::convert::ip_cidr::parse_cidr;
use crate::convert::timestamp::convert_from_date;
use crate::encode::base64::{Base64Options, decode_text};
use crate::encode::base64_image::{ImageFormat, decode_image_base64};
use crate::encode::gzip::decompress_text;
use crate::encode::jwt::decode_jwt;
use crate::encode::x509::parse_pem_certificates;
use crate::format::xml::{XmlIndent, format_xml};
use crate::graphic::color::parse_color;

/// Maximum input length inspected by smart detection to avoid UI pauses on huge clipboards.
const MAX_DETECT_BYTES: usize = 256 * 1024;

/// Returns candidate `(tool_key, confidence)` pairs sorted by confidence descending.
pub fn detect(text: &str) -> Vec<(&'static str, u8)> {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_DETECT_BYTES {
        return Vec::new();
    }

    let mut hits: Vec<(&'static str, u8)> = Vec::new();
    let push_hit = |hits: &mut Vec<(&'static str, u8)>, key: &'static str, score: u8| {
        if !hits.iter().any(|&(k, _)| k == key) {
            hits.push((key, score));
        }
    };

    // 0. PEM X.509 Certificate
    if trimmed.contains("-----BEGIN CERTIFICATE-----") && parse_pem_certificates(trimmed).is_ok() {
        push_hit(&mut hits, "cert-inspector", 99);
    }

    // 1. JWT (3 dot-separated Base64URL parts with JSON header containing "alg")
    if looks_like_jwt(trimmed) && decode_jwt(trimmed).is_ok() {
        push_hit(&mut hits, "jwt", 98);
    }

    // 2. UUID or ULID
    if (trimmed.len() <= 45 && uuid::Uuid::parse_str(trimmed).is_ok())
        || (trimmed.len() == 26 && ulid::Ulid::from_string(trimmed).is_ok())
    {
        push_hit(&mut hits, "uuid", 96);
    }

    // 3. JSON object or array
    if ((trimmed.starts_with('{') && trimmed.ends_with('}'))
        || (trimmed.starts_with('[') && trimmed.ends_with(']')))
        && serde_json::from_str::<serde_json::Value>(trimmed).is_ok()
    {
        push_hit(&mut hits, "json-formatter", 95);
        push_hit(&mut hits, "json-yaml", 80);
        push_hit(&mut hits, "json-toml", 78);
        push_hit(&mut hits, "json-to-code", 76);
        push_hit(&mut hits, "json-path", 75);
    }

    // 4. GZip Base64 (H4sI...)
    if trimmed.starts_with("H4sI") && trimmed.len() >= 16 && decompress_text(trimmed).is_ok() {
        push_hit(&mut hits, "gzip", 94);
    }

    // 5. Base64 Image (data:image/... or PNG/JPEG Base64 magic)
    if (trimmed.starts_with("data:image/")
        || trimmed.starts_with("iVBORw0KGgo")
        || trimmed.starts_with("/9j/"))
        && let Ok(img) = decode_image_base64(trimmed)
        && img.format != ImageFormat::Unknown
    {
        push_hit(&mut hits, "base64-image", 93);
    }

    // 6. XML
    if (trimmed.starts_with("<?xml")
        || (trimmed.starts_with('<') && trimmed.ends_with('>') && trimmed.contains("</")))
        && format_xml(trimmed, XmlIndent::TwoSpaces).is_ok()
    {
        push_hit(&mut hits, "xml-formatter", 92);
    }

    // 7. IP / CIDR subnet notation (e.g. 192.168.1.0/24 or 2001:db8::/32)
    if trimmed.contains('/') && !trimmed.contains('\n') && parse_cidr(trimmed).is_ok() {
        push_hit(&mut hits, "ip-cidr", 91);
    }

    // 8. Unix timestamp or ISO-8601 date/time
    if looks_like_timestamp(trimmed) || looks_like_iso_datetime(trimmed) {
        push_hit(&mut hits, "timestamp", 90);
    }

    // 9. Explicit Color syntax (#hex, rgb(), hsl(), 0xAARRGGBB)
    if looks_like_color_syntax(trimmed) && parse_color(trimmed).is_ok() {
        push_hit(&mut hits, "color", 88);
    }

    // 10. Unix symbolic chmod string (e.g. -rwxr-xr-x or rwxr-xr-x)
    if looks_like_chmod_symbolic(trimmed) && parse_chmod(trimmed).is_ok() {
        push_hit(&mut hits, "chmod", 87);
    }

    // 11. Cron expression (5 or 6 space-separated fields)
    if looks_like_cron(trimmed) {
        let count = trimmed.split_whitespace().count();
        if parse_cron(trimmed, count == 6, 5, DescribeLang::English).is_ok() {
            push_hit(&mut hits, "cron", 85);
        }
    }

    // 12. TOML document (section header or multiple key = value assignments)
    if hits.is_empty() && looks_like_toml(trimmed) {
        push_hit(&mut hits, "json-toml", 84);
    }

    // 13. URL encoded or URL with query parameters
    if looks_like_percent_encoded(trimmed)
        || ((trimmed.starts_with("http://") || trimmed.starts_with("https://"))
            && trimmed.contains('?'))
    {
        push_hit(&mut hits, "url", 82);
    }

    // 14. HTML entities
    if looks_like_html_entities(trimmed) {
        push_hit(&mut hits, "html", 80);
    }

    // 15. SQL query
    if hits.is_empty() && looks_like_sql(trimmed) {
        push_hit(&mut hits, "sql-formatter", 78);
    }

    // 16. CSV table (at least 2 consistent rows with >= 2 columns)
    if hits.is_empty() && looks_like_csv(trimmed) {
        push_hit(&mut hits, "csv-json", 77);
    }

    // 17. Multi-line YAML mapping
    if hits.is_empty() && looks_like_yaml(trimmed) {
        push_hit(&mut hits, "json-yaml", 76);
    }

    // 18. Base64 UTF-8 text (skip if already identified)
    if hits.is_empty() && looks_like_base64_text(trimmed) {
        push_hit(&mut hits, "base64-text", 72);
    }

    hits.sort_by_key(|a| std::cmp::Reverse(a.1));
    hits
}

fn looks_like_jwt(s: &str) -> bool {
    let s = s
        .strip_prefix("Bearer ")
        .or_else(|| s.strip_prefix("bearer "))
        .unwrap_or(s)
        .trim();
    let mut parts = s.split('.');
    match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(a), Some(b), Some(_), None) => a.len() >= 10 && b.len() >= 4,
        _ => false,
    }
}

fn looks_like_timestamp(s: &str) -> bool {
    let len = s.len();
    if len != 10 && len != 13 {
        return false;
    }
    if !s.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let Ok(val) = s.parse::<i64>() else {
        return false;
    };
    let secs = if len == 13 { val / 1000 } else { val };
    (100_000_000..=7_258_118_400).contains(&secs)
}

fn looks_like_color_syntax(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    (lower.starts_with('#') && matches!(lower.len(), 4 | 5 | 7 | 9))
        || lower.starts_with("rgb(")
        || lower.starts_with("rgba(")
        || lower.starts_with("hsl(")
        || lower.starts_with("hsla(")
        || (lower.starts_with("0x") && lower.len() == 10)
}

fn looks_like_cron(s: &str) -> bool {
    if s.contains('\n') || s.len() > 80 {
        return false;
    }
    let tokens: Vec<&str> = s.split_whitespace().collect();
    if tokens.len() != 5 && tokens.len() != 6 {
        return false;
    }
    tokens.iter().any(|t| {
        *t == "*"
            || t.contains('/')
            || t.contains('-')
            || t.contains(',')
            || t.chars().all(|c| c.is_ascii_digit())
    }) && tokens.iter().all(|t| {
        t.chars().all(|c| {
            c.is_ascii_alphanumeric() || matches!(c, '*' | '/' | '-' | ',' | '?' | 'L' | 'W' | '#')
        })
    })
}

fn looks_like_percent_encoded(s: &str) -> bool {
    let bytes = s.as_bytes();
    for i in 0..bytes.len().saturating_sub(2) {
        if bytes[i] == b'%' && bytes[i + 1].is_ascii_hexdigit() && bytes[i + 2].is_ascii_hexdigit()
        {
            return true;
        }
    }
    false
}

fn looks_like_iso_datetime(s: &str) -> bool {
    if s.contains('\n') || s.len() < 16 || s.len() > 40 {
        return false;
    }
    let b = s.as_bytes();
    let has_date_prefix = b.len() >= 10
        && b[0..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[7] == b'-'
        && b[8..10].iter().all(u8::is_ascii_digit)
        && (b[10] == b'T' || b[10] == b' ');
    has_date_prefix && convert_from_date(s, "UTC").is_ok()
}

fn looks_like_chmod_symbolic(s: &str) -> bool {
    (s.len() == 9 || s.len() == 10)
        && s.is_ascii()
        && s.bytes().all(|b| {
            matches!(
                b,
                b'-' | b'd' | b'l' | b'r' | b'w' | b'x' | b's' | b'S' | b't' | b'T'
            )
        })
        && (s.contains('r') || s.contains('w') || s.contains('x'))
}

fn looks_like_toml(s: &str) -> bool {
    let lines: Vec<&str> = s
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    if lines.len() < 2 {
        return false;
    }
    let has_eq = lines.iter().any(|l| l.contains(" = "));
    let has_table = lines
        .iter()
        .any(|l| l.starts_with('[') && l.ends_with(']') && !l.contains(':'));
    let eq_count = lines.iter().filter(|l| l.contains('=')).count();
    if !(has_eq && (has_table || eq_count >= 2)) {
        return false;
    }
    toml::from_str::<toml::Value>(s).is_ok_and(|v| v.as_table().is_some_and(|t| !t.is_empty()))
}

fn looks_like_sql(s: &str) -> bool {
    let upper = s.trim_start().to_ascii_uppercase();
    let starts_sql = upper.starts_with("SELECT ")
        || upper.starts_with("INSERT INTO ")
        || upper.starts_with("UPDATE ")
        || upper.starts_with("DELETE FROM ")
        || upper.starts_with("CREATE TABLE ")
        || upper.starts_with("WITH ");
    starts_sql
        && (upper.contains(" FROM ")
            || upper.contains(" VALUES")
            || upper.contains(" SET ")
            || upper.contains(" WHERE "))
}

fn looks_like_csv(s: &str) -> bool {
    if !s.contains('\n') || !s.contains(',') {
        return false;
    }
    let Ok(rows) = parse_csv_rows(s, CsvDelimiter::Comma) else {
        return false;
    };
    if rows.len() < 2 || rows[0].len() < 2 {
        return false;
    }
    let cols = rows[0].len();
    rows.iter().all(|r| r.len() == cols)
}

fn looks_like_yaml(s: &str) -> bool {
    if !s.contains('\n') || s.contains(" = ") {
        return false;
    }
    let kv_lines = s
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter(|l| {
            l.split_once(':').is_some_and(|(k, v)| {
                !k.is_empty() && !k.contains(' ') && (v.is_empty() || v.starts_with(' '))
            })
        })
        .count();
    if kv_lines < 2 {
        return false;
    }
    serde_yaml_ng::from_str::<serde_json::Value>(s)
        .is_ok_and(|v| v.as_object().is_some_and(|m| m.len() >= 2))
}

fn looks_like_html_entities(s: &str) -> bool {
    s.contains("&lt;")
        || s.contains("&gt;")
        || s.contains("&amp;")
        || s.contains("&quot;")
        || s.contains("&nbsp;")
        || (s.contains("&#") && s.contains(';'))
}

fn looks_like_base64_text(s: &str) -> bool {
    let cleaned: String = s.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    if cleaned.len() < 8 || !cleaned.len().is_multiple_of(4) {
        return false;
    }
    if !cleaned
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=' | b'-' | b'_'))
    {
        return false;
    }
    let url_safe = cleaned.contains('-') || cleaned.contains('_');
    let Ok(decoded) = decode_text(
        &cleaned,
        Base64Options {
            url_safe,
            no_pad: false,
        },
    ) else {
        return false;
    };
    let Some(text) = decoded.text else {
        return false;
    };
    if text.is_empty() || text == cleaned {
        return false;
    }
    // Require mostly printable characters so random ASCII strings don't false-positive
    let printable = text
        .chars()
        .filter(|&c| !c.is_control() || matches!(c, '\n' | '\r' | '\t'))
        .count();
    printable * 10 >= text.chars().count() * 9
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encode::gzip::compress_text;
    use crate::encode::jwt::{JwtAlg, encode_jwt};

    #[test]
    fn detects_jwt_json_xml_uuid_timestamp_color_cron_gzip_url_html_base64() {
        let jwt = encode_jwt("{}", r#"{"sub":"1"}"#, JwtAlg::Hs256, "k", false).unwrap();
        assert_eq!(detect(&jwt).first().map(|x| x.0), Some("jwt"));

        assert_eq!(
            detect(r#"{"hello": [1, 2]}"#).first().map(|x| x.0),
            Some("json-formatter")
        );

        assert_eq!(
            detect("<root><item>ok</item></root>").first().map(|x| x.0),
            Some("xml-formatter")
        );

        assert_eq!(
            detect("550e8400-e29b-41d4-a716-446655440000")
                .first()
                .map(|x| x.0),
            Some("uuid")
        );

        assert_eq!(detect("1700000000").first().map(|x| x.0), Some("timestamp"));
        assert_eq!(detect("#4F46E5").first().map(|x| x.0), Some("color"));
        assert_eq!(detect("*/15 * * * *").first().map(|x| x.0), Some("cron"));

        let gz = compress_text("hello world repeated ".repeat(5).as_str(), 6).unwrap();
        assert_eq!(detect(&gz.output).first().map(|x| x.0), Some("gzip"));

        assert_eq!(
            detect("hello%20world%2Ftest").first().map(|x| x.0),
            Some("url")
        );

        assert_eq!(
            detect("&lt;div&gt;hello&lt;/div&gt;").first().map(|x| x.0),
            Some("html")
        );

        assert_eq!(
            detect("SGVsbG8sIEZlYXRoZXJLaXQh").first().map(|x| x.0),
            Some("base64-text")
        );
    }

    #[test]
    fn detects_new_formats_cidr_toml_csv_sql_yaml_chmod_iso_ulid() {
        assert_eq!(
            detect("192.168.1.0/24").first().map(|x| x.0),
            Some("ip-cidr")
        );
        assert_eq!(
            detect("2026-12-05T16:30:00Z").first().map(|x| x.0),
            Some("timestamp")
        );
        assert_eq!(detect("-rwxr-xr-x").first().map(|x| x.0), Some("chmod"));
        assert_eq!(
            detect("01ARZ3NDEKTSV4RRFFQ69G5FAV").first().map(|x| x.0),
            Some("uuid")
        );
        assert_eq!(
            detect("[package]\nname = \"featherkit\"\nversion = \"0.2.1\"")
                .first()
                .map(|x| x.0),
            Some("json-toml")
        );
        assert_eq!(
            detect("name,age,city\nAlice,30,Tokyo\nBob,25,Beijing")
                .first()
                .map(|x| x.0),
            Some("csv-json")
        );
        assert_eq!(
            detect("SELECT id, name FROM users WHERE active = 1")
                .first()
                .map(|x| x.0),
            Some("sql-formatter")
        );
        assert_eq!(
            detect("name: FeatherKit\nversion: 0.2.1\noffline: true")
                .first()
                .map(|x| x.0),
            Some("json-yaml")
        );
    }

    #[test]
    fn plain_prose_produces_no_false_positives() {
        assert!(detect("").is_empty());
        assert!(detect("hello").is_empty());
        assert!(detect("Just a normal English sentence.").is_empty());
    }
}
