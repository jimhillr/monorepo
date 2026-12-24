//! The build script half of `design_system_i18n` (`design_system` decision
//! 0002, point 3): reads a crate's `locales/en-US/*.ftl` and writes one Rust
//! constant per message, with its argument names, so a misspelt id or a
//! missing argument fails to compile instead of showing on a page.
//!
//! ```ignore
//! // build.rs
//! fn main() -> Result<(), design_system_i18n_build::Error> {
//!     design_system_i18n_build::generate()
//! }
//! // src/msg.rs
//! include!(concat!(env!("OUT_DIR"), "/messages.rs"));
//! ```
//!
//! `schedule-next-game = Next game: { $team }` becomes
//! `msg::SCHEDULE_NEXT_GAME`, a `Message` that takes `team`.

mod args;
mod code;
mod parts;

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

pub use code::{Source, code};

/// The folder [`generate`] reads, beside the crate's `Cargo.toml`.
pub const EN_US: &str = "locales/en-US";

/// Why the messages couldn't be generated: one line per problem, each with
/// its file.
#[derive(PartialEq, Eq)]
pub struct Error(Vec<String>);

impl Error {
    /// The problems found.
    #[must_use]
    pub fn problems(&self) -> &[String] {
        &self.0
    }

    fn one(problem: String) -> Self {
        Error(vec![problem])
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0.join("\n"))
    }
}

/// The same as [`Display`](fmt::Display), because a build script that
/// returns an error prints its `Debug` form.
impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self}")
    }
}

impl std::error::Error for Error {}

/// Writes `$OUT_DIR/messages.rs` from the crate's [`EN_US`] folder. Call it
/// from `build.rs`; it reruns when the folder changes.
///
/// # Errors
///
/// When a file can't be read, doesn't parse, or holds a message Rust code
/// couldn't use (see [`code`]).
pub fn generate() -> Result<(), Error> {
    let var = |name: &str| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .ok_or_else(|| Error::one(format!("{name} is not set: call this from build.rs")))
    };
    let dir = var("CARGO_MANIFEST_DIR")?.join(EN_US);
    println!("cargo::rerun-if-changed={}", dir.display());
    let sources = read(&dir)?;
    let out = var("OUT_DIR")?.join("messages.rs");
    std::fs::write(&out, code(&sources)?)
        .map_err(|error| Error::one(format!("{}: {error}", out.display())))
}

/// The `.ftl` files of `dir`, by feature (the file name without `.ftl`).
///
/// # Errors
///
/// When the folder or a file in it can't be read.
pub fn read(dir: &Path) -> Result<Vec<Source>, Error> {
    let failed =
        |path: &Path, error: &std::io::Error| Error::one(format!("{}: {error}", path.display()));
    let mut files = BTreeMap::new();
    for entry in std::fs::read_dir(dir).map_err(|error| failed(dir, &error))? {
        let path = entry.map_err(|error| failed(dir, &error))?.path();
        if path.extension().is_none_or(|ext| ext != "ftl") {
            continue;
        }
        let text = std::fs::read_to_string(&path).map_err(|error| failed(&path, &error))?;
        let stem = path.file_stem().unwrap_or_default();
        files.insert(stem.to_string_lossy().into_owned(), text);
    }
    Ok(files
        .into_iter()
        .map(|(feature, text)| Source { feature, text })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_only_fluent_files_in_name_order() {
        let dir = tempfile::tempdir().unwrap();
        for (name, text) in [("b.ftl", "b = B\n"), ("a.ftl", "a = A\n"), ("a.toml", "")] {
            std::fs::write(dir.path().join(name), text).unwrap();
        }
        let sources = read(dir.path()).unwrap();
        let features: Vec<_> = sources.iter().map(|s| s.feature.as_str()).collect();
        assert_eq!(features, ["a", "b"]);
        assert_eq!(sources[0].text, "a = A\n");
    }

    #[test]
    fn a_missing_folder_is_named() {
        let error = read(Path::new("/no/such/folder")).unwrap_err();
        assert!(format!("{error:?}").starts_with("/no/such/folder: "));
    }
}
