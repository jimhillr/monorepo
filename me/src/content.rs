//! A small Markdown reader for the site's content files.
//!
//! The format (see `docs/content-format.md`):
//!
//! - `# Title` once, at the top.
//! - `## Section` and `### Item` headings.
//! - Paragraphs separated by blank lines.
//! - `Key: value` lines (a capitalized single-word key) are fields, such
//!   as `Image: fitness.webp` or `Years: 2016`.
//! - `- text` lines are bullets.

use std::path::Path;

/// Paragraphs, fields and bullets under one heading.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Block {
    pub paragraphs: Vec<String>,
    pub fields: Vec<(String, String)>,
    pub bullets: Vec<String>,
}

impl Block {
    /// The value of the first field named `key`.
    #[must_use]
    pub fn field(&self, key: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// Whether it holds nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.paragraphs.is_empty() && self.fields.is_empty() && self.bullets.is_empty()
    }
}

/// A `### Item` and what follows it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Item {
    pub title: String,
    pub block: Block,
}

/// A `## Section`, its own text and its items.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Section {
    pub title: String,
    pub block: Block,
    pub items: Vec<Item>,
}

/// One content file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Doc {
    pub title: String,
    pub block: Block,
    pub sections: Vec<Section>,
    /// The file's text, served as the page's Markdown copy (WEB-203).
    pub source: String,
}

impl Doc {
    /// The section titled `title`.
    #[must_use]
    pub fn section(&self, title: &str) -> Option<&Section> {
        self.sections.iter().find(|s| s.title == title)
    }

    /// The page's meta description: the `Description` field.
    #[must_use]
    pub fn description(&self) -> &str {
        self.block.field("Description").unwrap_or_default()
    }
}

/// Read and parse a content file.
///
/// # Errors
/// When the file can't be read or has no `# Title`.
pub fn load(path: &Path) -> anyhow::Result<Doc> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("reading {}: {e}", path.display()))?;
    let doc = parse(&text);
    anyhow::ensure!(!doc.title.is_empty(), "{} has no `# Title`", path.display());
    Ok(doc)
}

/// Parse content Markdown. Unknown lines become paragraph text.
#[must_use]
pub fn parse(text: &str) -> Doc {
    let mut doc = Doc {
        source: text.to_string(),
        ..Doc::default()
    };
    let mut paragraph: Vec<&str> = Vec::new();
    for line in text.lines().map(str::trim_end) {
        let heading = line
            .strip_prefix("### ")
            .map(|t| (3, t))
            .or_else(|| line.strip_prefix("## ").map(|t| (2, t)))
            .or_else(|| line.strip_prefix("# ").map(|t| (1, t)));
        if heading.is_some() || line.is_empty() || line.starts_with("- ") || field(line).is_some() {
            flush(&mut doc, &mut paragraph);
        }
        if let Some((level, title)) = heading {
            open(&mut doc, level, title.trim());
        } else if let Some(bullet) = line.strip_prefix("- ") {
            current(&mut doc).bullets.push(bullet.trim().to_string());
        } else if let Some((k, v)) = field(line) {
            current(&mut doc)
                .fields
                .push((k.to_string(), v.to_string()));
        } else if !line.is_empty() {
            paragraph.push(line.trim());
        }
    }
    flush(&mut doc, &mut paragraph);
    doc
}

fn open(doc: &mut Doc, level: u8, title: &str) {
    match level {
        1 => title.clone_into(&mut doc.title),
        2 => doc.sections.push(Section {
            title: title.to_string(),
            ..Section::default()
        }),
        _ => {
            if doc.sections.is_empty() {
                doc.sections.push(Section::default());
            }
            if let Some(section) = doc.sections.last_mut() {
                section.items.push(Item {
                    title: title.to_string(),
                    block: Block::default(),
                });
            }
        }
    }
}

/// `Key: value`, where the key is one capitalized word.
fn field(line: &str) -> Option<(&str, &str)> {
    let (key, value) = line.split_once(": ")?;
    let mut chars = key.chars();
    let first = chars.next()?;
    (first.is_ascii_uppercase()
        && chars.all(|c| c.is_ascii_lowercase())
        && !value.trim().is_empty())
    .then(|| (key, value.trim()))
}

fn current(doc: &mut Doc) -> &mut Block {
    match doc.sections.last_mut() {
        None => &mut doc.block,
        Some(section) => match section.items.last_mut() {
            Some(item) => &mut item.block,
            None => &mut section.block,
        },
    }
}

fn flush(doc: &mut Doc, paragraph: &mut Vec<&str>) {
    if !paragraph.is_empty() {
        let text = paragraph.join(" ");
        current(doc).paragraphs.push(text);
        paragraph.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "# Jim Hill\n\nBe better,\nbuild better.\n\nDescription: About Jim.\n\n## My Projects\n\nIntro.\n\n### Blue Eel\n\nLiteracy matters.\n\nImage: blue-eel.webp\nLink: https://blue.eel.education\n\n- one\n- two\n";

    #[test]
    fn parses_title_fields_sections_items_and_bullets() {
        let doc = parse(SAMPLE);
        assert_eq!(doc.title, "Jim Hill");
        assert_eq!(doc.block.paragraphs, vec!["Be better, build better."]);
        assert_eq!(doc.description(), "About Jim.");
        let section = doc.section("My Projects").cloned().unwrap_or_default();
        assert_eq!(section.block.paragraphs, vec!["Intro."]);
        let item = &section.items[0];
        assert_eq!(item.title, "Blue Eel");
        assert_eq!(item.block.paragraphs, vec!["Literacy matters."]);
        assert_eq!(item.block.field("Image"), Some("blue-eel.webp"));
        assert_eq!(item.block.field("Link"), Some("https://blue.eel.education"));
        assert_eq!(item.block.bullets, vec!["one", "two"]);
    }

    #[test]
    fn sentences_with_colons_stay_paragraphs() {
        let doc = parse("# T\n\nThe plan: build better things.\n");
        assert_eq!(doc.block.fields, Vec::<(String, String)>::new());
        assert_eq!(doc.block.paragraphs, vec!["The plan: build better things."]);
    }

    #[test]
    fn empty_blocks_report_empty() {
        assert!(Block::default().is_empty());
        assert!(!parse("# T\n\nText\n").block.is_empty());
    }
}
