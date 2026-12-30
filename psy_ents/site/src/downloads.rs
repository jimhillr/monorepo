//! The PDFs people can download from a book's page. They are the finished
//! book's own files in `../<edition>/books/`, kept in Git LFS like the
//! pictures, so the deploy brings them the same way (`psy_ents` decision
//! 0003).

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Context as _;

use crate::pack;

/// Cloudflare Pages serves no file over 25 MiB.
/// <https://developers.cloudflare.com/pages/platform/limits/>
pub const LARGEST: u64 = 25 * 1024 * 1024;

/// What a PDF is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `-spreads.pdf`: facing pages side by side, for a screen.
    Read,
    /// `-booklet.pdf`: letter sheets to print, fold and staple.
    Print,
}

impl Kind {
    pub const ALL: [Self; 2] = [Self::Read, Self::Print];

    const fn source(self) -> &'static str {
        match self {
            Self::Read => "spreads",
            Self::Print => "booklet",
        }
    }

    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Read => "To read on a screen",
            Self::Print => "To print at home",
        }
    }

    #[must_use]
    pub const fn help(self) -> &'static str {
        match self {
            Self::Read => "Two pages at a time, as in the open book.",
            Self::Print => {
                "Seven sheets of letter paper. Print on both sides, flip on the short edge, then fold and staple."
            }
        }
    }
}

/// One PDF of one book.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Download {
    pub kind: Kind,
    /// Where it is in the repo: the PDF, or its Git LFS pointer in CI.
    pub source: PathBuf,
    /// Its path on the site, named by its content, so browsers can keep it.
    pub path: String,
    pub bytes: u64,
}

impl Download {
    /// Its size as people read it, such as `14 MB`.
    #[must_use]
    pub fn size(&self) -> String {
        format!("{} MB", self.bytes.div_ceil(1_000_000))
    }
}

/// The PDFs of book `n` in one edition.
///
/// # Errors
/// When the edition has no folder for the book, a PDF is missing, or one is
/// too large to serve.
#[expect(
    clippy::disallowed_methods,
    reason = "looks for a book's PDFs in its edition's folder"
)]
pub fn find(site: &Path, edition: &str, n: usize, slug: &str) -> anyhow::Result<Vec<Download>> {
    let shelf = site.join("..").join(edition).join("books");
    let start = format!("{n:02}-");
    let name = fs::read_dir(&shelf)
        .with_context(|| shelf.display().to_string())?
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .find(|name| name.starts_with(&start))
        .with_context(|| format!("{} has no folder for book {n}", shelf.display()))?;
    Kind::ALL
        .into_iter()
        .map(|kind| {
            let source = shelf
                .join(&name)
                .join(format!("{name}-{}.pdf", kind.source()));
            let (digest, bytes) = pack::identity(&source)?;
            anyhow::ensure!(
                bytes <= LARGEST,
                "{} is too large to serve",
                source.display()
            );
            let ending = match kind {
                Kind::Read => "",
                Kind::Print => "-booklet",
            };
            Ok(Download {
                kind,
                path: format!(
                    "/downloads/{}/{slug}-psy-ents{ending}.pdf",
                    digest.get(..16).unwrap_or_default()
                ),
                source,
                bytes,
            })
        })
        .collect()
}
