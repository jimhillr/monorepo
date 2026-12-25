//! Every touch of the disk the desktop app makes outside SQLite, in one
//! place. The repository's lints flag each file call as a side effect;
//! they are allowed here, by name and with a reason, and nowhere else.

use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Whether a file is there.
#[must_use]
pub fn exists(path: &Path) -> bool {
    path.is_file()
}

/// The first bytes of a file, at most `count`.
///
/// # Errors
///
/// Fails when the file cannot be read.
#[expect(
    clippy::disallowed_types,
    reason = "reads the start of the database file the user chose, to tell what kind of file it is"
)]
pub fn first_bytes(path: &Path, count: usize) -> io::Result<Vec<u8>> {
    use std::io::Read;
    let mut bytes = Vec::with_capacity(count);
    std::fs::File::open(path)?
        .take(count as u64)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Gives a file another name in the same folder.
///
/// # Errors
///
/// Fails when the file cannot be renamed.
#[expect(
    clippy::disallowed_methods,
    reason = "renames the user's previous backup so the new one does not replace it"
)]
pub fn rename(from: &Path, to: &Path) -> io::Result<()> {
    std::fs::rename(from, to)
}

/// Deletes a file.
///
/// # Errors
///
/// Fails when the file cannot be deleted.
#[expect(
    clippy::disallowed_methods,
    reason = "deletes an archived backup past its thirty days, or a half-written file after a failure"
)]
pub fn remove(path: &Path) -> io::Result<()> {
    std::fs::remove_file(path)
}

/// The files in a folder whose names end in `.extension`, in any mix of
/// upper and lower case, each with the time it was last written.
///
/// # Errors
///
/// Fails when the folder cannot be read.
#[expect(
    clippy::disallowed_methods,
    reason = "lists the user's database folder to find archived backups past their thirty days"
)]
pub fn files_ending(folder: &Path, extension: &str) -> io::Result<Vec<(PathBuf, SystemTime)>> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        let path = entry.path();
        let matches = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case(extension));
        if matches && path.is_file() {
            found.push((path, entry.metadata()?.modified()?));
        }
    }
    Ok(found)
}

/// The text of the settings file, or nothing when there is none yet.
#[must_use]
#[expect(
    clippy::disallowed_methods,
    reason = "reads the program's own settings file"
)]
pub fn read_settings(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

/// Writes the settings file, making its folder first.
///
/// # Errors
///
/// Fails when the folder or the file cannot be written.
#[expect(
    clippy::disallowed_methods,
    reason = "writes the program's own settings file"
)]
pub fn write_settings(path: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(path, text)
}

/// The user's settings folder: `%APPDATA%` on Windows, and the usual
/// places elsewhere.
#[must_use]
#[expect(
    clippy::disallowed_methods,
    reason = "reads only the names of the user's own folders, to find where settings go"
)]
pub fn settings_folder() -> Option<PathBuf> {
    let folder = |name: &str| {
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if cfg!(windows) {
        folder("APPDATA")
    } else if cfg!(target_os = "macos") {
        folder("HOME").map(|home| home.join("Library").join("Application Support"))
    } else {
        folder("XDG_CONFIG_HOME").or_else(|| folder("HOME").map(|home| home.join(".config")))
    }
}

/// The user's documents folder, where the file windows start the first
/// time, as the original's did (My Documents).
#[must_use]
#[expect(
    clippy::disallowed_methods,
    reason = "reads only the name of the user's own home folder, to start the file windows in Documents"
)]
pub fn documents_folder() -> Option<PathBuf> {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })?;
    Some(PathBuf::from(home).join("Documents"))
}
