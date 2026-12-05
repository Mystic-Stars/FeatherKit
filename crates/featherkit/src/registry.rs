//! Tool registry, categories, metadata table, and search.

use cpui::IconName;
use serde::{Deserialize, Serialize};

use crate::i18n;

/// Stable identifier for every built-in FeatherKit tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ToolId {
    // Converters
    JsonYaml,
    Timestamp,
    NumberBase,
    Cron,
    // Encoders / Decoders
    Base64Text,
    Base64Image,
    Url,
    Html,
    Gzip,
    Jwt,
    Qr,
    Escape,
    // Formatters
    JsonFormatter,
    SqlFormatter,
    XmlFormatter,
    // Generators
    Hash,
    Uuid,
    Lorem,
    Password,
    // Graphics
    Color,
    // Testers
    Regex,
    JsonPath,
    // Text
    TextUtils,
    TextDiff,
    ListCompare,
    Markdown,
}

impl ToolId {
    /// Returns the stable kebab-case key for this tool.
    pub const fn key(self) -> &'static str {
        match self {
            Self::JsonYaml => "json-yaml",
            Self::Timestamp => "timestamp",
            Self::NumberBase => "number-base",
            Self::Cron => "cron",
            Self::Base64Text => "base64-text",
            Self::Base64Image => "base64-image",
            Self::Url => "url",
            Self::Html => "html",
            Self::Gzip => "gzip",
            Self::Jwt => "jwt",
            Self::Qr => "qr",
            Self::Escape => "escape",
            Self::JsonFormatter => "json-formatter",
            Self::SqlFormatter => "sql-formatter",
            Self::XmlFormatter => "xml-formatter",
            Self::Hash => "hash",
            Self::Uuid => "uuid",
            Self::Lorem => "lorem",
            Self::Password => "password",
            Self::Color => "color",
            Self::Regex => "regex",
            Self::JsonPath => "json-path",
            Self::TextUtils => "text-utils",
            Self::TextDiff => "text-diff",
            Self::ListCompare => "list-compare",
            Self::Markdown => "markdown",
        }
    }

    /// Parses a kebab-case tool key into a [`ToolId`].
    pub fn from_key(key: &str) -> Option<Self> {
        TOOLS.iter().find(|m| m.id.key() == key).map(|m| m.id)
    }
}

/// Top-level sidebar/home category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    Converters,
    Encoders,
    Formatters,
    Generators,
    Graphics,
    Testers,
    Text,
}

impl Category {
    /// All categories in sidebar display order.
    pub const ALL: &'static [Category] = &[
        Category::Converters,
        Category::Encoders,
        Category::Formatters,
        Category::Generators,
        Category::Graphics,
        Category::Testers,
        Category::Text,
    ];

    /// Fluent message ID for this category's localized name.
    pub const fn label_id(self) -> &'static str {
        match self {
            Self::Converters => "cat-converters",
            Self::Encoders => "cat-encoders",
            Self::Formatters => "cat-formatters",
            Self::Generators => "cat-generators",
            Self::Graphics => "cat-graphics",
            Self::Testers => "cat-testers",
            Self::Text => "cat-text",
        }
    }
}

/// Static metadata describing a tool in the UI and search index.
#[derive(Debug, Clone, Copy)]
pub struct ToolMeta {
    pub id: ToolId,
    pub category: Category,
    pub icon: IconName,
    pub name_id: &'static str,
    pub desc_id: &'static str,
    pub keywords: &'static [&'static str],
}

/// Master catalog of all 26 built-in tools.
pub const TOOLS: &[ToolMeta] = &[
    // Converters
    ToolMeta {
        id: ToolId::JsonYaml,
        category: Category::Converters,
        icon: IconName::ArrowLeftRight,
        name_id: "tool-json-yaml",
        desc_id: "tool-json-yaml.desc",
        keywords: &["json", "yaml", "yml", "convert", "转换"],
    },
    ToolMeta {
        id: ToolId::Timestamp,
        category: Category::Converters,
        icon: IconName::Clock,
        name_id: "tool-timestamp",
        desc_id: "tool-timestamp.desc",
        keywords: &[
            "timestamp",
            "unix",
            "epoch",
            "date",
            "time",
            "iso",
            "timezone",
            "时间戳",
            "日期",
        ],
    },
    ToolMeta {
        id: ToolId::NumberBase,
        category: Category::Converters,
        icon: IconName::Sigma,
        name_id: "tool-number-base",
        desc_id: "tool-number-base.desc",
        keywords: &[
            "base", "radix", "bin", "oct", "dec", "hex", "binary", "进制",
        ],
    },
    ToolMeta {
        id: ToolId::Cron,
        category: Category::Converters,
        icon: IconName::CalendarCheck,
        name_id: "tool-cron",
        desc_id: "tool-cron.desc",
        keywords: &["cron", "crontab", "schedule", "定时", "表达式"],
    },
    // Encoders / Decoders
    ToolMeta {
        id: ToolId::Base64Text,
        category: Category::Encoders,
        icon: IconName::FileBinary,
        name_id: "tool-base64-text",
        desc_id: "tool-base64-text.desc",
        keywords: &["base64", "b64", "encode", "decode", "编码", "解码"],
    },
    ToolMeta {
        id: ToolId::Base64Image,
        category: Category::Encoders,
        icon: IconName::FileImage,
        name_id: "tool-base64-image",
        desc_id: "tool-base64-image.desc",
        keywords: &["base64", "image", "png", "jpeg", "datauri", "图片"],
    },
    ToolMeta {
        id: ToolId::Url,
        category: Category::Encoders,
        icon: IconName::Link,
        name_id: "tool-url",
        desc_id: "tool-url.desc",
        keywords: &["url", "uri", "percent", "query", "encode", "decode", "链接"],
    },
    ToolMeta {
        id: ToolId::Html,
        category: Category::Encoders,
        icon: IconName::AngleBrackets,
        name_id: "tool-html",
        desc_id: "tool-html.desc",
        keywords: &["html", "entity", "entities", "escape", "实体"],
    },
    ToolMeta {
        id: ToolId::Gzip,
        category: Category::Encoders,
        icon: IconName::FileArchive,
        name_id: "tool-gzip",
        desc_id: "tool-gzip.desc",
        keywords: &["gzip", "gz", "compress", "decompress", "deflate", "压缩"],
    },
    ToolMeta {
        id: ToolId::Jwt,
        category: Category::Encoders,
        icon: IconName::Key,
        name_id: "tool-jwt",
        desc_id: "tool-jwt.desc",
        keywords: &["jwt", "token", "jws", "hs256", "auth", "bearer", "令牌"],
    },
    ToolMeta {
        id: ToolId::Qr,
        category: Category::Encoders,
        icon: IconName::Smartphone,
        name_id: "tool-qr",
        desc_id: "tool-qr.desc",
        keywords: &["qr", "qrcode", "barcode", "二维码"],
    },
    ToolMeta {
        id: ToolId::Escape,
        category: Category::Encoders,
        icon: IconName::Quote,
        name_id: "tool-escape",
        desc_id: "tool-escape.desc",
        keywords: &["escape", "unescape", "string", "unicode", "sql", "转义"],
    },
    // Formatters
    ToolMeta {
        id: ToolId::JsonFormatter,
        category: Category::Formatters,
        icon: IconName::Braces,
        name_id: "tool-json-formatter",
        desc_id: "tool-json-formatter.desc",
        keywords: &["json", "format", "pretty", "minify", "tree", "格式化"],
    },
    ToolMeta {
        id: ToolId::SqlFormatter,
        category: Category::Formatters,
        icon: IconName::Database,
        name_id: "tool-sql-formatter",
        desc_id: "tool-sql-formatter.desc",
        keywords: &["sql", "query", "format", "database", "数据库"],
    },
    ToolMeta {
        id: ToolId::XmlFormatter,
        category: Category::Formatters,
        icon: IconName::FileCode,
        name_id: "tool-xml-formatter",
        desc_id: "tool-xml-formatter.desc",
        keywords: &["xml", "html", "svg", "format", "minify", "格式化"],
    },
    // Generators
    ToolMeta {
        id: ToolId::Hash,
        category: Category::Generators,
        icon: IconName::Hash,
        name_id: "tool-hash",
        desc_id: "tool-hash.desc",
        keywords: &[
            "hash", "checksum", "md5", "sha1", "sha256", "sha512", "sha3", "crc32", "hmac", "哈希",
            "摘要", "校验",
        ],
    },
    ToolMeta {
        id: ToolId::Uuid,
        category: Category::Generators,
        icon: IconName::Asterisk,
        name_id: "tool-uuid",
        desc_id: "tool-uuid.desc",
        keywords: &["uuid", "guid", "ulid", "id", "v4", "v7", "生成"],
    },
    ToolMeta {
        id: ToolId::Lorem,
        category: Category::Generators,
        icon: IconName::AlignJustify,
        name_id: "tool-lorem",
        desc_id: "tool-lorem.desc",
        keywords: &["lorem", "ipsum", "placeholder", "dummy", "text", "假文"],
    },
    ToolMeta {
        id: ToolId::Password,
        category: Category::Generators,
        icon: IconName::LockKeyhole,
        name_id: "tool-password",
        desc_id: "tool-password.desc",
        keywords: &["password", "passphrase", "secret", "random", "密码"],
    },
    // Graphics
    ToolMeta {
        id: ToolId::Color,
        category: Category::Graphics,
        icon: IconName::Palette,
        name_id: "tool-color",
        desc_id: "tool-color.desc",
        keywords: &[
            "color", "colour", "hex", "rgb", "hsl", "hsv", "cmyk", "wcag", "颜色", "色板",
        ],
    },
    // Testers
    ToolMeta {
        id: ToolId::Regex,
        category: Category::Testers,
        icon: IconName::Regex,
        name_id: "tool-regex",
        desc_id: "tool-regex.desc",
        keywords: &["regex", "regexp", "pattern", "match", "replace", "正则"],
    },
    ToolMeta {
        id: ToolId::JsonPath,
        category: Category::Testers,
        icon: IconName::Filter,
        name_id: "tool-json-path",
        desc_id: "tool-json-path.desc",
        keywords: &["jsonpath", "json", "query", "path", "rfc9535", "查询"],
    },
    // Text
    ToolMeta {
        id: ToolId::TextUtils,
        category: Category::Text,
        icon: IconName::Type,
        name_id: "tool-text-utils",
        desc_id: "tool-text-utils.desc",
        keywords: &[
            "text",
            "case",
            "camel",
            "snake",
            "kebab",
            "sort",
            "dedup",
            "stats",
            "word",
            "count",
            "大小写",
            "文本",
            "统计",
            "排序",
        ],
    },
    ToolMeta {
        id: ToolId::TextDiff,
        category: Category::Text,
        icon: IconName::Compare,
        name_id: "tool-text-diff",
        desc_id: "tool-text-diff.desc",
        keywords: &["diff", "compare", "patch", "对比", "差异"],
    },
    ToolMeta {
        id: ToolId::ListCompare,
        category: Category::Text,
        icon: IconName::SplitView,
        name_id: "tool-list-compare",
        desc_id: "tool-list-compare.desc",
        keywords: &[
            "list",
            "set",
            "union",
            "intersect",
            "diff",
            "集合",
            "交集",
            "并集",
        ],
    },
    ToolMeta {
        id: ToolId::Markdown,
        category: Category::Text,
        icon: IconName::Markdown,
        name_id: "tool-markdown",
        desc_id: "tool-markdown.desc",
        keywords: &["markdown", "md", "preview", "render", "预览"],
    },
];

/// Returns static metadata for `id`.
pub fn meta(id: ToolId) -> &'static ToolMeta {
    TOOLS
        .iter()
        .find(|m| m.id == id)
        .expect("every ToolId must be present in TOOLS")
}

/// Iterates over all tools belonging to `category`.
pub fn tools_in(category: Category) -> impl Iterator<Item = &'static ToolMeta> {
    TOOLS.iter().filter(move |m| m.category == category)
}

/// Searches tools by localized name, description, category name, key, and keywords.
///
/// Prefix matches on the localized name rank first, followed by substring name matches,
/// keyword/key matches, and description/category matches.
pub fn search(query: &str) -> Vec<ToolId> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return TOOLS.iter().map(|m| m.id).collect();
    }

    let mut scored: Vec<(u8, usize, ToolId)> = Vec::new();
    for (index, item) in TOOLS.iter().enumerate() {
        let name = i18n::msg(item.name_id).to_string().to_lowercase();
        let desc = i18n::msg(item.desc_id).to_string().to_lowercase();
        let cat = i18n::msg(item.category.label_id())
            .to_string()
            .to_lowercase();

        let score = if name.starts_with(&q) {
            0
        } else if name.contains(&q) {
            1
        } else if item.id.key().contains(&q)
            || item.keywords.iter().any(|k| k.to_lowercase().contains(&q))
        {
            2
        } else if desc.contains(&q) || cat.contains(&q) {
            3
        } else {
            continue;
        };
        scored.push((score, index, item.id));
    }

    scored.sort_by_key(|&(rank, index, _)| (rank, index));
    scored.into_iter().map(|(_, _, id)| id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn all_tool_keys_are_unique_and_roundtrip() {
        let mut keys = HashSet::new();
        for item in TOOLS {
            assert!(
                keys.insert(item.id.key()),
                "duplicate key {}",
                item.id.key()
            );
            assert_eq!(ToolId::from_key(item.id.key()), Some(item.id));
            assert_eq!(meta(item.id).id, item.id);
        }
        assert_eq!(TOOLS.len(), 26);
    }

    #[test]
    fn search_ranks_prefix_matches_first() {
        crate::i18n::translations().install();
        let results = search("base64");
        assert!(results.len() >= 2);
        assert!(matches!(
            results[0],
            ToolId::Base64Text | ToolId::Base64Image
        ));

        let jwt = search("jwt");
        assert_eq!(jwt.first(), Some(&ToolId::Jwt));

        let empty = search("zzz-nonexistent-tool-xyz");
        assert!(empty.is_empty());
    }
}
