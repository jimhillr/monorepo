//! An edition's words: `books.json`, or for version 1, which has none, its
//! Markdown manuscripts.

use std::fs;
use std::path::Path;

use anyhow::Context as _;
use serde::Deserialize;

/// One two-page opening of the story.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Spread {
    /// Its science word; empty on the first and last.
    pub word: String,
    /// The verse, with `*science*` and `~pretend power~` marks.
    pub lines: Vec<String>,
}

/// The words of one book in one edition.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Manuscript {
    pub n: usize,
    pub title: String,
    /// The part of science it is about, such as `Forces and motion`. Named
    /// from version 3 on.
    pub sub: Option<String>,
    pub spreads: Vec<Spread>,
}

/// Every book's words in an edition's `manuscripts` folder.
///
/// # Errors
/// When a manuscript can't be read.
#[expect(clippy::disallowed_methods, reason = "reads the manuscripts")]
pub fn read(folder: &Path) -> anyhow::Result<Vec<Manuscript>> {
    let json = folder.join("books.json");
    if json.exists() {
        let text = fs::read_to_string(&json).with_context(|| json.display().to_string())?;
        return serde_json::from_str(&text).with_context(|| json.display().to_string());
    }
    let mut all = Vec::new();
    for file in fs::read_dir(folder).with_context(|| folder.display().to_string())? {
        let file = file?;
        // `01-go-climbing.md` is book 1; the README has no number.
        let name = file.file_name().to_string_lossy().into_owned();
        let Some(n) = name.split('-').next().and_then(|n| n.parse().ok()) else {
            continue;
        };
        all.push(from_markdown(n, &fs::read_to_string(file.path())?));
    }
    Ok(all)
}

/// Read a manuscript page: its title, then a heading, the verse and a
/// picture note for each spread.
fn from_markdown(n: usize, text: &str) -> Manuscript {
    let mut title = String::new();
    let mut spreads: Vec<Spread> = Vec::new();
    let mut in_verse = false;
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix("# ") {
            title = name.to_string();
        } else if let Some(heading) = line.strip_prefix("## ") {
            in_verse = heading.starts_with("Spread ");
            if in_verse {
                let word = heading.split_once("): ").map_or("", |(_, word)| word);
                let word = if word.starts_with("the day ") {
                    ""
                } else {
                    word
                };
                spreads.push(Spread {
                    word: word.to_string(),
                    lines: Vec::new(),
                });
            }
        } else if line.starts_with("*Picture:") {
            in_verse = false;
        } else if let Some(spread) = spreads.last_mut().filter(|_| in_verse && !line.is_empty()) {
            // Bold in Markdown is one star in `books.json`.
            spread.lines.push(line.replace("**", "*"));
        }
    }
    Manuscript {
        n,
        title,
        sub: None,
        spreads,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_markdown_manuscript_gives_its_verse_and_words() {
        let page = "# Go Out!\n\nBook 1 of 11.\n\n- **Humans:** Kate\n\n\
            ## Spread 1 (pages 1 and 2): the day begins\n\nTrees grow.  \n\n*Picture: a path.*\n\n\
            ## Spread 2 (pages 3 and 4): force\n\nA push  \nis a **force**.\n\n*Picture: a wall.*\n\n\
            ## Real or pretend? (on the last spread)\n\n- **Real science:** force.\n";
        let spread = |word: &str, lines: &[&str]| Spread {
            word: word.into(),
            lines: lines.iter().map(ToString::to_string).collect(),
        };
        assert_eq!(
            from_markdown(1, page),
            Manuscript {
                n: 1,
                title: "Go Out!".into(),
                sub: None,
                spreads: vec![
                    spread("", &["Trees grow."]),
                    spread("force", &["A push", "is a *force*."]),
                ],
            }
        );
    }
}
