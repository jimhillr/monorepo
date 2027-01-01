//! The Markdown copy of each page (WEB-203) and `llms.txt` (WEB-202).

use std::fmt::Write as _;

use design_system_copyright::notice;

use crate::books::{Book, plain};
use crate::pages::{DESCRIPTION, PRIVACY, made};
use crate::{SITE_NAME, SITE_URL};

#[must_use]
pub fn home(books: &[Book], year: i64) -> String {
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
        notice(year)
    );
    out
}

#[must_use]
pub fn book(book: &Book, year: i64) -> String {
    let mut out = format!(
        "# {}\n\n{}\n\nScience words: {}.\n",
        book.title,
        book.about(),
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
    if !book.downloads.is_empty() {
        out.push_str("\n## Download this book\n\n");
        for file in &book.downloads {
            let _ = writeln!(
                out,
                "- [{}]({SITE_URL}{}) (PDF, {}): {}",
                file.kind.title(),
                file.path,
                file.size(),
                file.kind.help()
            );
        }
    }
    let _ = write!(out, "\n{}\n", notice(year));
    out
}

#[must_use]
pub fn privacy(year: i64) -> String {
    let parts = PRIVACY.map(|(title, text)| format!("## {title}\n\n{text}\n"));
    format!("# Privacy\n\n{}\n{}\n", parts.join("\n"), notice(year))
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
