//! Markdown parser producing a clean native block model for CPUI rendering.

use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

/// One inline styled text run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MdRun {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
    pub link: Option<String>,
}

/// Top-level Markdown block rendered natively with CPUI widgets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MdBlock {
    Heading {
        level: u8,
        runs: Vec<MdRun>,
    },
    Paragraph(Vec<MdRun>),
    CodeBlock {
        lang: String,
        code: String,
    },
    BlockQuote(Vec<MdBlock>),
    List {
        ordered: bool,
        start: u64,
        items: Vec<Vec<MdRun>>,
    },
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    Rule,
    Image {
        alt: String,
        url: String,
    },
}

/// Parses Markdown text (with GFM tables, strikethrough, and task lists) into native blocks.
pub fn parse_markdown(input: &str) -> Vec<MdBlock> {
    if input.trim().is_empty() {
        return Vec::new();
    }

    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(input, opts);
    let mut blocks: Vec<MdBlock> = Vec::new();

    // Active block collectors
    let mut in_heading: Option<u8> = None;
    let mut in_code: Option<(String, String)> = None;
    let mut in_quote: Option<Vec<MdBlock>> = None;
    let mut in_list: Option<(bool, u64, Vec<Vec<MdRun>>)> = None;
    let mut in_list_item = false;
    let mut in_table = false;
    let mut in_table_head = false;
    let mut table_headers: Vec<String> = Vec::new();
    let mut table_rows: Vec<Vec<String>> = Vec::new();
    let mut current_row: Vec<String> = Vec::new();
    let mut current_cell = String::new();
    let mut in_cell = false;

    let mut runs: Vec<MdRun> = Vec::new();
    let mut bold = false;
    let mut italic = false;
    let mut link: Option<String> = None;
    let mut in_image: Option<(String, String)> = None;

    let push_block =
        |block: MdBlock, in_quote: &mut Option<Vec<MdBlock>>, blocks: &mut Vec<MdBlock>| {
            if let Some(q) = in_quote.as_mut() {
                q.push(block);
            } else {
                blocks.push(block);
            }
        };

    for event in parser {
        match event {
            Event::Start(tag) => match tag {
                Tag::Heading { level, .. } => {
                    in_heading = Some(heading_num(level));
                    runs.clear();
                }
                Tag::Paragraph => {
                    if !in_list_item {
                        runs.clear();
                    }
                }
                Tag::CodeBlock(kind) => {
                    let lang = match kind {
                        CodeBlockKind::Fenced(l) => l.into_string(),
                        CodeBlockKind::Indented => String::new(),
                    };
                    in_code = Some((lang, String::new()));
                }
                Tag::BlockQuote(_) => {
                    in_quote = Some(Vec::new());
                }
                Tag::List(start) => {
                    in_list = Some((start.is_some(), start.unwrap_or(1), Vec::new()));
                }
                Tag::Item => {
                    in_list_item = true;
                    runs.clear();
                }
                Tag::Table(_) => {
                    in_table = true;
                    table_headers.clear();
                    table_rows.clear();
                }
                Tag::TableHead => {
                    in_table_head = true;
                    current_row.clear();
                }
                Tag::TableRow => {
                    current_row.clear();
                }
                Tag::TableCell => {
                    in_cell = true;
                    current_cell.clear();
                }
                Tag::Strong => bold = true,
                Tag::Emphasis => italic = true,
                Tag::Link { dest_url, .. } => link = Some(dest_url.into_string()),
                Tag::Image { dest_url, .. } => {
                    in_image = Some((String::new(), dest_url.into_string()));
                }
                _ => {}
            },
            Event::End(tag) => match tag {
                TagEnd::Heading(_) => {
                    if let Some(level) = in_heading.take() {
                        push_block(
                            MdBlock::Heading {
                                level,
                                runs: std::mem::take(&mut runs),
                            },
                            &mut in_quote,
                            &mut blocks,
                        );
                    }
                }
                TagEnd::Paragraph => {
                    if !in_list_item && !runs.is_empty() {
                        push_block(
                            MdBlock::Paragraph(std::mem::take(&mut runs)),
                            &mut in_quote,
                            &mut blocks,
                        );
                    }
                }
                TagEnd::CodeBlock => {
                    if let Some((lang, code)) = in_code.take() {
                        push_block(
                            MdBlock::CodeBlock {
                                lang,
                                code: code.trim_end_matches('\n').to_owned(),
                            },
                            &mut in_quote,
                            &mut blocks,
                        );
                    }
                }
                TagEnd::BlockQuote(_) => {
                    if let Some(q) = in_quote.take() {
                        blocks.push(MdBlock::BlockQuote(q));
                    }
                }
                TagEnd::Item => {
                    in_list_item = false;
                    if let Some((_, _, ref mut items)) = in_list {
                        items.push(std::mem::take(&mut runs));
                    }
                }
                TagEnd::List(_) => {
                    if let Some((ordered, start, items)) = in_list.take() {
                        push_block(
                            MdBlock::List {
                                ordered,
                                start,
                                items,
                            },
                            &mut in_quote,
                            &mut blocks,
                        );
                    }
                }
                TagEnd::TableCell => {
                    in_cell = false;
                    current_row.push(std::mem::take(&mut current_cell));
                }
                TagEnd::TableHead => {
                    in_table_head = false;
                    table_headers = std::mem::take(&mut current_row);
                }
                TagEnd::TableRow => {
                    if !in_table_head {
                        table_rows.push(std::mem::take(&mut current_row));
                    }
                }
                TagEnd::Table => {
                    in_table = false;
                    push_block(
                        MdBlock::Table {
                            headers: std::mem::take(&mut table_headers),
                            rows: std::mem::take(&mut table_rows),
                        },
                        &mut in_quote,
                        &mut blocks,
                    );
                }
                TagEnd::Strong => bold = false,
                TagEnd::Emphasis => italic = false,
                TagEnd::Link => link = None,
                TagEnd::Image => {
                    if let Some((alt, url)) = in_image.take() {
                        push_block(MdBlock::Image { alt, url }, &mut in_quote, &mut blocks);
                    }
                }
                _ => {}
            },
            Event::Text(text) => {
                if let Some((_, ref mut code)) = in_code {
                    code.push_str(&text);
                } else if let Some((ref mut alt, _)) = in_image {
                    alt.push_str(&text);
                } else if in_table && in_cell {
                    current_cell.push_str(&text);
                } else {
                    runs.push(MdRun {
                        text: text.into_string(),
                        bold,
                        italic,
                        code: false,
                        link: link.clone(),
                    });
                }
            }
            Event::Code(text) => {
                if in_table && in_cell {
                    current_cell.push_str(&text);
                } else {
                    runs.push(MdRun {
                        text: text.into_string(),
                        bold,
                        italic,
                        code: true,
                        link: link.clone(),
                    });
                }
            }
            Event::SoftBreak => {
                if in_table && in_cell {
                    current_cell.push(' ');
                } else {
                    runs.push(MdRun {
                        text: " ".to_owned(),
                        bold: false,
                        italic: false,
                        code: false,
                        link: None,
                    });
                }
            }
            Event::HardBreak => {
                runs.push(MdRun {
                    text: "\n".to_owned(),
                    bold: false,
                    italic: false,
                    code: false,
                    link: None,
                });
            }
            Event::Rule => {
                push_block(MdBlock::Rule, &mut in_quote, &mut blocks);
            }
            Event::TaskListMarker(checked) => {
                runs.push(MdRun {
                    text: if checked { "[x] " } else { "[ ] " }.to_owned(),
                    bold: true,
                    italic: false,
                    code: true,
                    link: None,
                });
            }
            _ => {}
        }
    }

    blocks
}

fn heading_num(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_headings_lists_code_and_tables() {
        let md = "# Title\n\nHello **world** with `code` and [link](https://cpui.io).\n\n```rust\nfn main() {}\n```\n\n- item 1\n- item 2\n\n| A | B |\n|---|---|\n| 1 | 2 |\n";
        let blocks = parse_markdown(md);
        assert!(matches!(blocks[0], MdBlock::Heading { level: 1, .. }));
        assert!(
            blocks
                .iter()
                .any(|b| matches!(b, MdBlock::CodeBlock { .. }))
        );
        assert!(blocks.iter().any(|b| matches!(b, MdBlock::List { .. })));
        assert!(blocks.iter().any(|b| matches!(b, MdBlock::Table { .. })));
    }
}
