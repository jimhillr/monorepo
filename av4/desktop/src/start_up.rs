//! How the program was started: by itself, or by double-clicking a
//! database; and whether another copy is running already.
//!
//! Ported from the start of `Gs_Get_Last_Used` in `Av4_Load.bas` and of
//! `Form_Load` in `Av4_Main.Frm`.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::window::PROGRAM;

/// The word the original's file association put before the database's name.
const AUTOSTART: &str = "AUTOSTART";

/// The title of the question about a double-clicked database.
pub const DATABASE_WARNING_TITLE: &str = "AV4 Database Warning";

/// The title of the message about a second copy.
pub const DUPLICATE_TITLE: &str = "... Duplicate Instance ...";

/// What a second copy says before it closes.
pub const DUPLICATE_MESSAGE: &str = "Another copy of AV4 is already running. If this copy can not be seen, then a reboot may be required to clear up the issue.";

/// The database named on the command line, which is how the system says
/// that one was double-clicked. `arguments` are those after the program's
/// own name. Options (a leading `-`) are not databases.
pub fn database_asked_for(arguments: impl IntoIterator<Item = OsString>) -> Option<PathBuf> {
    arguments
        .into_iter()
        .find(|argument| {
            !argument.is_empty()
                && !argument.eq_ignore_ascii_case(AUTOSTART)
                && !argument.to_string_lossy().starts_with('-')
        })
        .map(|argument| std::path::absolute(&argument).unwrap_or_else(|_| argument.into()))
}

/// What is asked before a double-clicked database is opened.
#[must_use]
pub fn double_click_question(database: &Path) -> String {
    format!(
        "{PROGRAM} was launched by double clicking a DATABASE file.\r\n\r\nThis will open: \r\n\r\n{}\r\n\r\nThis may ==NOT== be your last used Database!\r\n\r\nDo You Wish to Continue?",
        database.display()
    )
}

/// The file a running copy holds on to, beside the settings file.
#[must_use]
pub fn lock_file(settings_file: &Path) -> PathBuf {
    settings_file.with_extension("LCK")
}
