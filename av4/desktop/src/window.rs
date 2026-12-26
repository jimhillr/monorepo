//! What the main window shows at any moment: its title, the date and time
//! strip, the status bar, and which buttons and menu entries can be used.
//! No drawing here, so every rule can be tested without a screen.
//!
//! Ported from `Form_Load`, `Form_Activate`, `Timer1_Timer` and the
//! `Ms_..._Database` routines of `Av4_Main.Frm`, and `Gfs_Title` of
//! `Av4_Common.bas`.

use av4_core::campaign::{self, Campaign};
use chrono::NaiveDateTime;

use crate::layout::{BackupChoice, Screen};
use crate::{clock, menus};

/// The program's short name, as the original used it in titles and
/// messages.
pub const PROGRAM: &str = "AV4";

/// The title every message box carries.
pub const MESSAGE_TITLE: &str = "Customer Management System";

/// The database that is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenDatabase {
    /// Its file, as the user chose it.
    pub path: String,
    /// The campaign Options says is current.
    pub campaign: Campaign,
}

/// The main window's state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MainWindow {
    /// The open database, if there is one.
    pub database: Option<OpenDatabase>,
    /// Whether a database has been closed since the program started. The
    /// title bar says so until another is opened.
    pub closed_one: bool,
    /// Whether this copy is registered.
    pub registered: bool,
    /// Who it is registered to; empty when nobody.
    pub registered_name: String,
    /// The words in the status bar.
    pub status: String,
    /// The choice in the "Backup Options" box.
    pub backup: BackupChoice,
    /// The "Compact DB on Exit" tick box.
    pub compact_on_exit: bool,
    /// The last databases used, newest first.
    pub recent: Vec<String>,
}

impl MainWindow {
    /// The title bar. With a database open it names the campaign, the
    /// year and the version; after Close it says no database is open; at
    /// the start with none it is only the standing, as the original's was.
    #[must_use]
    pub fn title(&self, version: &str) -> String {
        match &self.database {
            Some(database) => campaign::window_title(database.campaign, version, self.registered),
            None if self.closed_one => format!("{PROGRAM} (No Database Open)"),
            None => format!(" {}", self.standing()),
        }
    }

    fn standing(&self) -> &'static str {
        if self.registered {
            "Registered"
        } else {
            "Evaluation"
        }
    }

    /// The lines of the date and time strip: the date and time, then
    /// which database is open. The path is in capitals with spaces round
    /// each separator, so a long one can wrap.
    #[must_use]
    pub fn clock_lines(&self, now: NaiveDateTime) -> Vec<String> {
        let mut lines = vec![clock::long_date_and_time(now)];
        match &self.database {
            Some(database) => {
                lines.push("Current Database File is: ".to_owned());
                lines.push(spaced_path(&database.path));
            }
            None => lines.push("No Database is open.".to_owned()),
        }
        lines
    }

    /// The words on the "Registered To:" strip: empty until the copy is
    /// registered to someone.
    #[must_use]
    pub fn registered_to(&self) -> String {
        if self.registered_name.trim().is_empty() {
            String::new()
        } else {
            format!("Registered To: {}", self.registered_name)
        }
    }

    /// Whether the "<== Your Name ?" button shows: only in a registered
    /// copy with a name.
    #[must_use]
    pub fn shows_your_name(&self) -> bool {
        self.registered && !self.registered_name.trim().is_empty()
    }

    /// Whether one of the large buttons can be pressed. Exit always can;
    /// the rest need an open database.
    #[must_use]
    pub fn screen_enabled(&self, screen: Screen) -> bool {
        screen == Screen::Exit || self.database.is_some()
    }

    /// Whether Next and Previous Campaign can be pressed.
    #[must_use]
    pub fn campaign_buttons_enabled(&self) -> bool {
        self.database.is_some()
    }

    /// What the menus need to draw themselves.
    #[must_use]
    pub fn menu_context(&self) -> menus::Context {
        menus::Context {
            database_open: self.database.is_some(),
            registered: self.registered,
            recent: self.recent.clone(),
        }
    }
}

/// A path in capitals with a space each side of every separator.
#[must_use]
pub fn spaced_path(path: &str) -> String {
    path.to_uppercase()
        .replace('\\', " \\ ")
        .replace('/', " / ")
}

/// The status bar after a database is opened. The spelling is the
/// original's.
#[must_use]
pub fn opened_status(path: &str) -> String {
    format!("{} has been opened sucessfully.", path.to_uppercase())
}

/// The status bar after a database is created. The spelling is the
/// original's.
#[must_use]
pub fn created_status(path: &str) -> String {
    format!("{} has been created sucessfully.", path.to_uppercase())
}

/// The status bar after a database is closed.
#[must_use]
pub fn closed_status(path: &str) -> String {
    format!("{} has been closed.", path.to_uppercase())
}

/// What the original said at the start when there was no database to
/// open.
#[must_use]
pub fn no_database_message() -> String {
    format!(
        "No Database has been Opened.\r\n\r\nWhen the {PROGRAM} Main Menu appears, please use the File Menu to:\r\n\r\nOpen an Existing Database.\r\nCreate a New Database.\r\nSelect a previously created database from the list at the bottom of the File Menu (if present)."
    )
}

/// What the original asked at the start when it had not been closed
/// properly the time before.
#[must_use]
pub fn not_closed_properly_question(database: &str) -> String {
    format!(
        "The previous execution of {PROGRAM} did not terminate normally.  \r\nAbnormal termination can corrupt the database.  \r\nWhen the database is re-opened a fatal error may occur.  \r\nIf this happens, restart the computer, start {PROGRAM}, then use File/Repair to attempt a database repair.  If the repair does not complete normally, restart the computer then start {PROGRAM} and use File/Restore to restore your last good backup database to a new database.\r\n\r\nDo you wish to open your current database: {database}.\r\n\r\n"
    )
}

/// The warning about a database with SAMPLE anywhere in its name, in
/// any mix of upper and lower case. `None` for any other name.
#[must_use]
pub fn sample_database_warning(path: &str) -> Option<String> {
    let upper = path.to_uppercase();
    upper.contains("SAMPLE").then(|| {
        format!(
            "Warning: The current database may be the Sample DB.\r\nUse File/Close, File/New Database to create a new database for your customers/orders.\r\n\r\n{upper}"
        )
    })
}

/// The question before a database is created on the desktop.
pub const DESKTOP_QUESTION: &str = "Warning:  Your DATABASE should not be created on the desktop.  Use My Documents or a User Created folder.\r\n\r\nDo you wish to continue and create your database on the desktop?";

/// The question when a database that looks like a product file is opened.
pub const PRODUCT_FILE_QUESTION: &str = "This database appears to be a product import database.  This database should be imported by Utilities/Product Import and not opened directly as a customer order database.\r\rDo you wish to CONTINUE?";

/// The title of that question's box.
pub const PRODUCT_FILE_TITLE: &str = "Product Database Warning";

/// What Restore says when it has finished, before the program closes.
#[must_use]
pub fn restore_complete_message() -> String {
    format!(
        "Restore Complete.\r\n\r\n{PROGRAM} will now exit, please restart {PROGRAM} and your restored database will be opened."
    )
}
