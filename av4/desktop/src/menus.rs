//! The main window's menus, taken from the original's own form as
//! release 5.12.8 carries it: the same entries, in the same order, with
//! the same words and Alt-key letters. File, Help and Register are as
//! they were in the layout file of v5.8.30 (`Av4_Main.Frm`); Misc changed
//! (docs/legacy/main-window.md).
//!
//! The menus are a table, so an entry a later release added is one more
//! row in [`MENUS`] and one more [`Command`].

/// What choosing a menu entry does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Command {
    /// File, New Database.
    NewDatabase,
    /// File, Open Existing Database.
    OpenDatabase,
    /// File, Close Database.
    CloseDatabase,
    /// File, Backup Database.
    BackupDatabase,
    /// File, Restore Backup.
    RestoreBackup,
    /// File, Repair Database.
    RepairDatabase,
    /// File, Compact Database.
    CompactDatabase,
    /// File, Exit.
    Exit,
    /// File, one of the last ten databases used, counted from 1.
    OpenRecent(u8),
    /// File, Upload File or Database. Left out of the port.
    Upload,
    /// File, Download File. Left out of the port.
    Download,
    /// File, Import Product Database.
    ImportProductDatabase,
    /// Misc, Print Screen.
    PrintScreen,
    /// Misc, Reset Screen Size / Position: this window only.
    ResetScreenSize,
    /// Misc, Reset All Screens Sizes / Positions.
    ResetAllScreenSizes,
    /// Misc, Reset All Grids.
    ResetGrids,
    /// Help, Help.
    Help,
    /// Help, About.
    About,
    /// Help, Order This Software.
    OrderThisSoftware,
    /// Register, Enter Registration Code.
    EnterRegistrationCode,
}

/// When an entry can be chosen. The original turned File entries on and
/// off as a database was opened and closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enabled {
    /// Whether or not a database is open.
    Always,
    /// Only while a database is open.
    DatabaseOpen,
    /// Only while no database is open.
    DatabaseClosed,
}

/// When an entry is on the menu at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    /// Always.
    Always,
    /// Never: the port leaves it out (docs/legacy/screens-and-reports.md).
    LeftOut,
    /// Only in a copy that is not registered.
    Unregistered,
}

/// One line of a menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    /// Something to choose.
    Entry(Entry),
    /// A dividing line.
    Separator,
    /// Where the last ten databases used are listed, while no database is
    /// open.
    RecentDatabases,
}

/// A menu entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The words, with `&` before the Alt-key letter.
    pub caption: &'static str,
    /// What it does.
    pub command: Command,
    /// When it can be chosen.
    pub enabled: Enabled,
    /// When it is on the menu.
    pub shown: Shown,
    /// Its shortcut key, if it has one.
    pub shortcut: Option<&'static str>,
}

/// A menu on the menu bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Menu {
    /// The word on the menu bar, with `&` before the Alt-key letter.
    pub caption: &'static str,
    /// Its lines, top to bottom.
    pub items: &'static [Item],
}

const fn entry(caption: &'static str, command: Command, enabled: Enabled) -> Item {
    Item::Entry(Entry {
        caption,
        command,
        enabled,
        shown: Shown::Always,
        shortcut: None,
    })
}

const fn special(
    caption: &'static str,
    command: Command,
    shown: Shown,
    shortcut: Option<&'static str>,
) -> Item {
    Item::Entry(Entry {
        caption,
        command,
        enabled: Enabled::Always,
        shown,
        shortcut,
    })
}

/// The most databases the File menu remembers.
pub const RECENT_LIMIT: u8 = 10;

/// The File menu (`Mnu_File_Sub` 0 to 24).
pub const FILE: Menu = Menu {
    caption: "&File",
    items: &[
        entry(
            "&New Database",
            Command::NewDatabase,
            Enabled::DatabaseClosed,
        ),
        entry(
            "&Open Existing Database",
            Command::OpenDatabase,
            Enabled::DatabaseClosed,
        ),
        entry(
            "&Close Database",
            Command::CloseDatabase,
            Enabled::DatabaseOpen,
        ),
        entry(
            "&Backup Database",
            Command::BackupDatabase,
            Enabled::DatabaseOpen,
        ),
        entry(
            "&Restore Backup",
            Command::RestoreBackup,
            Enabled::DatabaseClosed,
        ),
        entry(
            "&Repair Database",
            Command::RepairDatabase,
            Enabled::DatabaseClosed,
        ),
        entry(
            "&Compact Database",
            Command::CompactDatabase,
            Enabled::DatabaseClosed,
        ),
        Item::Separator,
        entry("E&xit", Command::Exit, Enabled::Always),
        Item::Separator,
        Item::RecentDatabases,
        Item::Separator,
        special(
            "Upload File or Database",
            Command::Upload,
            Shown::LeftOut,
            None,
        ),
        special("Download File", Command::Download, Shown::LeftOut, None),
        Item::Separator,
        entry(
            "&Import Product Database",
            Command::ImportProductDatabase,
            Enabled::DatabaseOpen,
        ),
    ],
};

/// The Misc menu (`Mnu_Options_Sub` 0 to 4). "Positon" is how the
/// original spells it on this window.
pub const MISC: Menu = Menu {
    caption: "&Misc",
    items: &[
        entry("&Print Screen", Command::PrintScreen, Enabled::Always),
        entry(
            "&Reset Screen Size / Positon",
            Command::ResetScreenSize,
            Enabled::Always,
        ),
        Item::Separator,
        entry(
            "&Reset All Screens Sizes / Positions",
            Command::ResetAllScreenSizes,
            Enabled::Always,
        ),
        entry("&Reset All Grids", Command::ResetGrids, Enabled::Always),
    ],
};

/// The Help menu (`Mnu_Help_Sub` 0 to 2).
pub const HELP: Menu = Menu {
    caption: "&Help",
    items: &[
        special("&Help", Command::Help, Shown::Always, Some("F1")),
        entry("&About", Command::About, Enabled::Always),
        special(
            "&Order This Software",
            Command::OrderThisSoftware,
            Shown::Unregistered,
            None,
        ),
    ],
};

/// The Register menu (`Mnu_Register_Sub` 0).
pub const REGISTER: Menu = Menu {
    caption: "&Register ",
    items: &[entry(
        "Enter Registration Code",
        Command::EnterRegistrationCode,
        Enabled::Always,
    )],
};

/// The menu bar, left to right.
pub const MENUS: [Menu; 4] = [FILE, MISC, HELP, REGISTER];

/// What the menus need to know about the program to draw themselves.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Context {
    /// Whether a database is open.
    pub database_open: bool,
    /// Whether this copy is registered.
    pub registered: bool,
    /// The last databases used, newest first, at most ten.
    pub recent: Vec<String>,
}

/// One line of a menu as drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// Something to choose.
    Entry {
        /// The words, with `&` before the Alt-key letter if there is one.
        caption: String,
        /// What it does.
        command: Command,
        /// Whether it can be chosen now.
        enabled: bool,
        /// Its shortcut key.
        shortcut: Option<&'static str>,
    },
    /// A dividing line.
    Separator,
}

impl Menu {
    /// The lines to draw now. Hidden entries are gone, and so is a
    /// dividing line left with nothing on one side of it.
    #[must_use]
    pub fn lines(&self, context: &Context) -> Vec<Line> {
        let mut lines = Vec::new();
        for item in self.items {
            match item {
                Item::Entry(entry) => {
                    if entry.is_shown(context) {
                        lines.push(Line::Entry {
                            caption: entry.caption.to_owned(),
                            command: entry.command,
                            enabled: entry.is_enabled(context),
                            shortcut: entry.shortcut,
                        });
                    }
                }
                Item::Separator => {
                    if !matches!(lines.last(), None | Some(Line::Separator)) {
                        lines.push(Line::Separator);
                    }
                }
                Item::RecentDatabases => lines.extend(recent_lines(context)),
            }
        }
        if lines.last() == Some(&Line::Separator) {
            lines.pop();
        }
        lines
    }
}

impl Entry {
    /// Whether the entry is on the menu now.
    #[must_use]
    pub fn is_shown(&self, context: &Context) -> bool {
        match self.shown {
            Shown::Always => true,
            Shown::LeftOut => false,
            Shown::Unregistered => !context.registered,
        }
    }

    /// Whether the entry can be chosen now.
    #[must_use]
    pub fn is_enabled(&self, context: &Context) -> bool {
        match self.enabled {
            Enabled::Always => true,
            Enabled::DatabaseOpen => context.database_open,
            Enabled::DatabaseClosed => !context.database_open,
        }
    }
}

/// The last databases used, as "1: path" lines. The original showed them
/// only while no database was open (`mShowLastUsed`).
fn recent_lines(context: &Context) -> Vec<Line> {
    if context.database_open {
        return Vec::new();
    }
    (1..=RECENT_LIMIT)
        .zip(&context.recent)
        .map(|(number, path)| Line::Entry {
            caption: format!("{number}: {path}"),
            command: Command::OpenRecent(number),
            enabled: true,
            shortcut: None,
        })
        .collect()
}
