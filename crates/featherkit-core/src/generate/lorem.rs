//! Lorem Ipsum generator supporting Latin and Chinese placeholder text.

use rand::RngExt;

/// Generation unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoremUnit {
    Words,
    Sentences,
    #[default]
    Paragraphs,
}

/// Placeholder prose language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoremLang {
    #[default]
    Latin,
    Chinese,
}

/// Configuration for [`generate_lorem`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoremOptions {
    pub unit: LoremUnit,
    pub count: usize,
    pub lang: LoremLang,
    pub start_with_lorem: bool,
}

impl Default for LoremOptions {
    fn default() -> Self {
        Self {
            unit: LoremUnit::Paragraphs,
            count: 3,
            lang: LoremLang::Latin,
            start_with_lorem: true,
        }
    }
}

const LATIN_WORDS: &[&str] = &[
    "lorem",
    "ipsum",
    "dolor",
    "sit",
    "amet",
    "consectetur",
    "adipiscing",
    "elit",
    "sed",
    "do",
    "eiusmod",
    "tempor",
    "incididunt",
    "ut",
    "labore",
    "et",
    "dolore",
    "magna",
    "aliqua",
    "enim",
    "ad",
    "minim",
    "veniam",
    "quis",
    "nostrud",
    "exercitation",
    "ullamco",
    "laboris",
    "nisi",
    "aliquip",
    "ex",
    "ea",
    "commodo",
    "consequat",
    "duis",
    "aute",
    "irure",
    "in",
    "reprehenderit",
    "voluptate",
    "velit",
    "esse",
    "cillum",
    "fugiat",
    "nulla",
    "pariatur",
    "excepteur",
    "sint",
    "occaecat",
    "cupidatat",
    "non",
    "proident",
    "sunt",
    "culpa",
    "qui",
    "officia",
    "deserunt",
    "mollit",
    "anim",
    "id",
    "est",
    "laborum",
    "integer",
    "vitae",
    "justo",
    "eget",
    "cursus",
    "turpis",
    "massa",
    "tincidunt",
    "dui",
    "ornare",
    "lectus",
    "arcu",
    "bibendum",
    "varius",
    "vel",
    "pharetra",
    "placerat",
    "vestibulum",
    "morbi",
    "blandit",
    "faucibus",
    "interdum",
    "posuere",
    "sollicitudin",
    "aliquam",
    "ultrices",
    "sagittis",
    "orci",
    "porta",
    "nibh",
];

const CHINESE_PHRASES: &[&str] = &[
    "轻如羽毛",
    "清风拂面",
    "行云流水",
    "日出东方",
    "万物复苏",
    "星河灿烂",
    "岁序更替",
    "山高水长",
    "云卷云舒",
    "春暖花开",
    "静水流深",
    "知行合一",
    "厚积薄发",
    "精益求精",
    "大道至简",
    "明察秋毫",
    "匠心独运",
    "融会贯通",
    "循序渐进",
    "水到渠成",
    "得心应手",
    "游刃有余",
    "举重若轻",
    "一目了然",
    "简洁高效",
    "稳定可靠",
    "清晰直观",
    "自然流畅",
    "方寸之间",
    "井然有序",
    "恰如其分",
    "从容不迫",
    "温润如玉",
    "松柏长青",
    "海纳百川",
    "千帆竞发",
    "百舸争流",
    "气象万千",
    "生机勃勃",
    "欣欣向荣",
];

/// Generates placeholder text according to `opts`.
pub fn generate_lorem(opts: LoremOptions) -> String {
    let count = opts.count.clamp(1, 100);
    let mut rng = rand::rng();
    match opts.lang {
        LoremLang::Latin => generate_latin(opts.unit, count, opts.start_with_lorem, &mut rng),
        LoremLang::Chinese => generate_chinese(opts.unit, count, &mut rng),
    }
}

fn generate_latin(
    unit: LoremUnit,
    count: usize,
    start_with_lorem: bool,
    rng: &mut impl rand::Rng,
) -> String {
    match unit {
        LoremUnit::Words => {
            let mut words = Vec::with_capacity(count);
            let opening = ["Lorem", "ipsum", "dolor", "sit", "amet"];
            for i in 0..count {
                if start_with_lorem && i < opening.len() {
                    words.push(opening[i]);
                } else {
                    words.push(LATIN_WORDS[rng.random_range(0..LATIN_WORDS.len())]);
                }
            }
            words.join(" ")
        }
        LoremUnit::Sentences => {
            let mut out = Vec::with_capacity(count);
            for i in 0..count {
                out.push(latin_sentence(start_with_lorem && i == 0, rng));
            }
            out.join(" ")
        }
        LoremUnit::Paragraphs => {
            let mut paras = Vec::with_capacity(count);
            for p in 0..count {
                let sents = rng.random_range(3..=6);
                let mut buf = Vec::with_capacity(sents);
                for s in 0..sents {
                    buf.push(latin_sentence(start_with_lorem && p == 0 && s == 0, rng));
                }
                paras.push(buf.join(" "));
            }
            paras.join("\n\n")
        }
    }
}

fn latin_sentence(opening: bool, rng: &mut impl rand::Rng) -> String {
    if opening {
        return "Lorem ipsum dolor sit amet, consectetur adipiscing elit.".to_owned();
    }
    let len = rng.random_range(7..=15);
    let mut words = Vec::with_capacity(len);
    for i in 0..len {
        let w = LATIN_WORDS[rng.random_range(0..LATIN_WORDS.len())];
        if i == 0 {
            let mut chars = w.chars();
            let cap = match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            };
            words.push(cap);
        } else {
            words.push(w.to_owned());
        }
    }
    let mut sentence = words.join(" ");
    sentence.push('.');
    sentence
}

fn generate_chinese(unit: LoremUnit, count: usize, rng: &mut impl rand::Rng) -> String {
    match unit {
        LoremUnit::Words => {
            let mut out = Vec::with_capacity(count);
            for _ in 0..count {
                out.push(CHINESE_PHRASES[rng.random_range(0..CHINESE_PHRASES.len())]);
            }
            out.join(" ")
        }
        LoremUnit::Sentences => {
            let mut out = Vec::with_capacity(count);
            for _ in 0..count {
                out.push(chinese_sentence(rng));
            }
            out.join("")
        }
        LoremUnit::Paragraphs => {
            let mut paras = Vec::with_capacity(count);
            for _ in 0..count {
                let sents = rng.random_range(3..=5);
                let mut para = String::new();
                for _ in 0..sents {
                    para.push_str(&chinese_sentence(rng));
                }
                paras.push(para);
            }
            paras.join("\n\n")
        }
    }
}

fn chinese_sentence(rng: &mut impl rand::Rng) -> String {
    let clauses = rng.random_range(2..=4);
    let mut parts = Vec::with_capacity(clauses);
    for _ in 0..clauses {
        let phrases = rng.random_range(1..=2);
        let mut clause = String::new();
        for _ in 0..phrases {
            clause.push_str(CHINESE_PHRASES[rng.random_range(0..CHINESE_PHRASES.len())]);
        }
        parts.push(clause);
    }
    format!("{}。", parts.join("，"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_latin_and_chinese() {
        let latin = generate_lorem(LoremOptions {
            unit: LoremUnit::Paragraphs,
            count: 2,
            lang: LoremLang::Latin,
            start_with_lorem: true,
        });
        assert!(latin.starts_with("Lorem ipsum"));
        assert_eq!(latin.split("\n\n").count(), 2);

        let zh = generate_lorem(LoremOptions {
            unit: LoremUnit::Sentences,
            count: 3,
            lang: LoremLang::Chinese,
            start_with_lorem: false,
        });
        assert_eq!(zh.matches('。').count(), 3);
    }
}
