//! Every touch of the disk the suite makes outside SQLite, in one
//! place. The repository's lints flag each file call as a side effect;
//! they are allowed here, by name and with a reason, and nowhere else.

use std::io;
use std::path::Path;

/// A whole file as bytes.
///
/// # Errors
///
/// Fails when the file cannot be read.
#[expect(
    clippy::disallowed_methods,
    reason = "reads a plan, a log or a database copy of a test run"
)]
pub fn read(path: &Path) -> io::Result<Vec<u8>> {
    std::fs::read(path)
}

/// A whole file as text.
///
/// # Errors
///
/// Fails when the file cannot be read or is not text.
pub fn read_text(path: &Path) -> io::Result<String> {
    String::from_utf8(read(path)?)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

/// Writes a file, making its folder first.
///
/// # Errors
///
/// Fails when the folder or the file cannot be written.
#[expect(
    clippy::disallowed_methods,
    reason = "writes a test run's own results folder"
)]
pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(path, bytes)
}

/// Adds a line to the end of a file, so a run that stops half way
/// keeps what it had.
///
/// # Errors
///
/// Fails when the file cannot be written.
#[expect(clippy::disallowed_types, reason = "adds to the log of a test run")]
pub fn append_line(path: &Path, line: &str) -> io::Result<()> {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    file.write_all(line.as_bytes())?;
    file.write_all(b"\n")
}

/// Copies a file, making the folder it goes to first.
///
/// # Errors
///
/// Fails when the file cannot be copied.
pub fn copy(from: &Path, to: &Path) -> io::Result<()> {
    write(to, &read(from)?)
}

/// The names of the files in a folder, sorted. Empty when there is no
/// such folder.
///
/// # Errors
///
/// Fails when the folder is there and cannot be read.
#[expect(
    clippy::disallowed_methods,
    reason = "lists the database copies of a test run"
)]
pub fn file_names(folder: &Path) -> io::Result<Vec<String>> {
    if !folder.is_dir() {
        return Ok(Vec::new());
    }
    let mut names = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        names.push(entry?.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    Ok(names)
}

/// Deletes a file if it is there.
///
/// # Errors
///
/// Fails when the file is there and cannot be deleted.
#[expect(
    clippy::disallowed_methods,
    reason = "clears the last run's log before a new run"
)]
pub fn remove(path: &Path) -> io::Result<()> {
    if path.is_file() {
        std::fs::remove_file(path)
    } else {
        Ok(())
    }
}
