//! XML formatting and minification preserving comments, CDATA, and declarations.

use std::io::Cursor;

use quick_xml::events::Event;
use quick_xml::{Reader, Writer};

use crate::{CoreError, CoreResult};

/// Indentation mode for XML formatting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum XmlIndent {
    #[default]
    TwoSpaces,
    FourSpaces,
    Tab,
    Minify,
}

/// Formats or minifies an XML document according to `indent`.
pub fn format_xml(input: &str, indent: XmlIndent) -> CoreResult<String> {
    if input.trim().is_empty() {
        return Ok(String::new());
    }

    let mut reader = Reader::from_str(input);
    reader.config_mut().trim_text(true);

    let mut writer = match indent {
        XmlIndent::TwoSpaces => Writer::new_with_indent(Cursor::new(Vec::new()), b' ', 2),
        XmlIndent::FourSpaces => Writer::new_with_indent(Cursor::new(Vec::new()), b' ', 4),
        XmlIndent::Tab => Writer::new_with_indent(Cursor::new(Vec::new()), b'\t', 1),
        XmlIndent::Minify => Writer::new(Cursor::new(Vec::new())),
    };

    loop {
        match reader.read_event() {
            Ok(Event::Eof) => break,
            Ok(Event::Text(e)) if e.is_empty() => continue,
            Ok(event) => {
                writer
                    .write_event(event)
                    .map_err(|e| CoreError::invalid_input(e.to_string()))?;
            }
            Err(err) => {
                let pos = reader.error_position() as usize;
                let (line, col) = byte_offset_to_line_col(input, pos);
                return Err(CoreError::parse(err.to_string(), Some(line), Some(col)));
            }
        }
    }

    let bytes = writer.into_inner().into_inner();
    String::from_utf8(bytes).map_err(|e| CoreError::invalid_input(e.to_string()))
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
    fn formats_preserves_comments_and_cdata() {
        let src =
            r#"<?xml version="1.0"?><root><!-- note --><item><![CDATA[<raw>]]></item></root>"#;
        let pretty = format_xml(src, XmlIndent::TwoSpaces).unwrap();
        assert!(pretty.contains("<!-- note -->"));
        assert!(pretty.contains("<![CDATA[<raw>]]>"));
        assert!(pretty.contains('\n'));

        let mini = format_xml(&pretty, XmlIndent::Minify).unwrap();
        assert!(!mini.contains('\n'));
    }

    #[test]
    fn malformed_xml_reports_error() {
        let err = format_xml("<root><unclosed></root>", XmlIndent::TwoSpaces).unwrap_err();
        assert!(matches!(err, CoreError::Parse { .. }));
    }
}
