//! The Markdown copy of each page (WEB-203) and `llms.txt` (WEB-202).

use std::fmt::Write as _;

use crate::books::{Book, plain};
use crate::pages::{DESCRIPTION, PRIVACY, made};
use crate::shell::copyright;
use crate::{SITE_NAME, SITE_URL};

#[must_use]
pub fn home(books: &[Book], year: &str) -> String {
    let mut out = format!("# {SITE_NAME}\n\n{DESCRIPTION}\n\n## Books\n\n");
    for book in books {
        let _ = writeln!(
            out,
            "{}. [{}]({SITE_URL}{}.md): {}",
            book.entry.n,
            book.title,
            book.path(),
            book.entry.blurb
        );
    }
    let _ = write!(
        out,
        "\n## How the books are made\n\n{}\n\n{}\n",
        made(books).join("\n\n"),
        copyright(year)
    );
    out
}

#[must_use]
pub fn book(book: &Book, year: &str) -> String {
    let mut out = format!(
        "# {}\n\n{}\n\nScience words: {}.\n",
        book.title,
        book.entry.blurb,
        book.words().join(", ")
    );
    for (i, spread) in book.spreads.iter().enumerate() {
        let verse: Vec<String> = spread.lines.iter().map(|l| plain(l)).collect();
        let _ = write!(
            out,
            "\n## Story pages {} and {}\n\n{}\n",
            2 * i + 1,
            2 * i + 2,
            verse.join("  \n")
        );
    }
    let _ = write!(out, "\n{}\n", copyright(year));
    out
}

#[must_use]
pub fn privacy() -> String {
    let parts = PRIVACY.map(|(title, text)| format!("## {title}\n\n{text}\n"));
    format!("# Privacy\n\n{}", parts.join("\n"))
}

#[must_use]
pub fn llms(books: &[Book]) -> String {
    let mut out = format!(
        "# {SITE_NAME}\n\n> {DESCRIPTION}\n\n## Pages\n\n- [Home]({SITE_URL}/index.md): the project and every book\n- [Privacy]({SITE_URL}/privacy.md): nothing is collected\n\n## Books\n\n"
    );
    for book in books {
        let _ = writeln!(
            out,
            "- [{}]({SITE_URL}{}.md): the whole story in verse",
            book.title,
            book.path()
        );
    }
    out
}
