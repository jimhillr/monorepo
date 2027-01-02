//! The program behind the main window: the open database, the settings
//! file and the window's state, and what each button and menu entry does
//! to them. The screen only calls these and shows what they return.

use std::path::{Path, PathBuf};

use chrono::{Datelike, NaiveDateTime};
use rusqlite::Connection;

use crate::layout::BackupChoice;
use crate::settings::{self, Settings};
use crate::window::{self, MainWindow, OpenDatabase};
use crate::{disk, files, recent};

const COMPACT_TICK: &str = "Compress";
/// The key each backup choice is remembered under in `[AV4_MAIN]`.
const fn backup_key(choice: BackupChoice) -> &'static str {
    match choice {
        BackupChoice::None => "OptBackupNone",
        BackupChoice::Manual => "OptBackupManual",
        BackupChoice::Auto => "OptBackupAuto",
    }
}

const BACKUP_CHOICES: [BackupChoice; 3] =
    [BackupChoice::Auto, BackupChoice::Manual, BackupChoice::None];

fn saved_backup_choice(settings: &Settings) -> BackupChoice {
    BACKUP_CHOICES
        .into_iter()
        .find(|choice| {
            settings
                .get(settings::MAIN, backup_key(*choice))
                .is_some_and(|value| value.eq_ignore_ascii_case("true"))
        })
        .unwrap_or_default()
}

const LAST_STATUS: &str = "LastStatus";
const RUNNING: &str = "Running";
const ENDED_OK: &str = "Ended-OK";

/// The folder each file window opens in, remembered between runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Folder {
    /// New and Open.
    OpenDatabase,
    /// Backup.
    Backup,
    /// Restore, the backup to read.
    RestoreFrom,
    /// Restore, the new database to make.
    RestoreTo,
}

impl Folder {
    const fn key(self) -> &'static str {
        match self {
            Folder::OpenDatabase => "LastOpenDatabasePath",
            Folder::Backup => "LastBackupPath",
            Folder::RestoreFrom => "LastRestoreFromPath",
            Folder::RestoreTo => "LastRestoreToPath",
        }
    }
}

/// The running program.
#[derive(Debug, Default)]
pub struct App {
    /// What the main window shows.
    pub window: MainWindow,
    /// Whether slow work is going on, such as bringing in an old database.
    /// Until it is done only Exit answers.
    pub working: bool,
    db: Option<Connection>,
    /// The database last opened, kept after Close as the original kept
    /// it, so it is the one reopened at the next start.
    last_database: Option<String>,
    settings: Settings,
    settings_file: Option<PathBuf>,
    /// A database of the original that was to be opened at the start. It
    /// has to be brought into a new one first, which is the screen's to ask.
    old_database: Option<PathBuf>,
}

impl App {
    /// Starts the program from its settings file. Nothing is opened yet.
    #[must_use]
    pub fn load(settings_file: Option<PathBuf>) -> App {
        let settings = settings_file
            .as_deref()
            .map(|file| Settings::parse(&disk::read_settings(file)))
            .unwrap_or_default();
        let window = MainWindow {
            backup: saved_backup_choice(&settings),
            compact_on_exit: settings.ticked(COMPACT_TICK),
            recent: recent::list(&settings),
            ..MainWindow::default()
        };
        App {
            window,
            working: false,
            db: None,
            last_database: recent::last_database(&settings),
            settings,
            settings_file,
            old_database: None,
        }
    }

    /// The question to ask before reopening the last database, when the
    /// program was not closed properly the time before and that database
    /// is still there.
    #[must_use]
    pub fn not_closed_properly_question(&self) -> Option<String> {
        let database = self.last_database.as_deref()?;
        let running = self.settings.get(settings::PROGRAM_STATUS, LAST_STATUS) == Some(RUNNING);
        (running && disk::exists(Path::new(database)))
            .then(|| window::not_closed_properly_question(database))
    }

    /// Takes the database the program was started with, by double-clicking
    /// it, as the one to open instead of the last one used. `None` when the
    /// person was asked and did not want it: then nothing is opened.
    ///
    /// # Errors
    ///
    /// Fails with what to tell the user when its name is not one the
    /// program opens. Then nothing is opened either.
    pub fn start_with(&mut self, database: Option<&Path>) -> files::Result<()> {
        self.last_database = None;
        if let Some(database) = database {
            files::check_name(database)?;
            self.last_database = Some(database.display().to_string());
        }
        Ok(())
    }

    /// The database of the original that was to be opened at the start, to
    /// be brought into a new one. Given once.
    pub fn take_old_database(&mut self) -> Option<PathBuf> {
        self.old_database.take()
    }

    /// Reopens the database that was open last time, unless `reopen` is
    /// false, and marks the program as running. Returns what to tell the
    /// user, in order.
    pub fn start(&mut self, reopen: bool) -> Vec<String> {
        let mut messages = Vec::new();
        let last = self.last_database.clone().filter(|_| reopen);
        if !reopen {
            self.last_database = None;
        }
        if let Some(database) = last {
            if disk::exists(Path::new(&database)) {
                if let Err(error) = self.open_database(Path::new(&database)) {
                    self.last_database = None;
                    if matches!(error, files::Error::Legacy(_)) {
                        self.old_database = Some(PathBuf::from(&database));
                    } else {
                        messages.push(error.to_string());
                    }
                }
            } else {
                self.last_database = None;
                messages.push(format!(
                    "{database}\r\nNot Found.\r\nPlease use File/Open to open an existing database."
                ));
            }
        }
        if self.db.is_none() && self.old_database.is_none() {
            messages.push(window::no_database_message());
        }
        self.settings
            .set(settings::PROGRAM_STATUS, LAST_STATUS, RUNNING);
        self.save_settings();
        messages
    }

    /// Says in the status bar that slow work has started, or with `None`
    /// that it is over.
    pub fn set_working(&mut self, status: Option<&str>) {
        self.working = status.is_some();
        status
            .unwrap_or_default()
            .clone_into(&mut self.window.status);
    }

    /// Whether a database is open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.db.is_some()
    }

    /// The open database's file.
    #[must_use]
    pub fn database_path(&self) -> Option<PathBuf> {
        self.window
            .database
            .as_ref()
            .map(|database| PathBuf::from(&database.path))
    }

    /// The folder a file window should open in: where that kind of
    /// window was last used, or Documents.
    #[must_use]
    pub fn folder(&self, folder: Folder) -> Option<PathBuf> {
        self.settings
            .get(settings::PATHS, folder.key())
            .filter(|path| !path.is_empty())
            .map(PathBuf::from)
            .or_else(disk::documents_folder)
    }

    fn remember_folder(&mut self, folder: Folder, file: &Path) {
        if let Some(parent) = file.parent() {
            self.settings
                .set(settings::PATHS, folder.key(), &parent.display().to_string());
        }
    }

    /// File, New Database: makes the file, opens it and says so in the
    /// status bar.
    ///
    /// # Errors
    ///
    /// Fails with what to tell the user.
    pub fn new_database(&mut self, path: &Path, now: NaiveDateTime) -> files::Result<()> {
        let year = u16::try_from(now.year()).unwrap_or(2000);
        let db = files::create(path, year)?;
        self.remember_folder(Folder::OpenDatabase, path);
        self.opened(db, path, window::created_status)
    }

    /// File, Open Existing Database, or one of the last ten.
    ///
    /// # Errors
    ///
    /// Fails with what to tell the user.
    pub fn open_database(&mut self, path: &Path) -> files::Result<()> {
        let db = files::open(path)?;
        self.remember_folder(Folder::OpenDatabase, path);
        self.opened(db, path, window::opened_status)
    }

    fn opened(
        &mut self,
        db: Connection,
        path: &Path,
        status: fn(&str) -> String,
    ) -> files::Result<()> {
        let campaign = av4_core::db::current_campaign(&db)?;
        let path = path.display().to_string();
        self.window.status = status(&path);
        self.window.database = Some(OpenDatabase {
            path: path.clone(),
            campaign,
        });
        self.last_database = Some(path);
        self.db = Some(db);
        Ok(())
    }

    /// Whether the open database looks like a product file opened by
    /// mistake, which the original asked about before going on.
    #[must_use]
    pub fn looks_like_product_file(&self) -> bool {
        self.db
            .as_ref()
            .is_some_and(|db| files::looks_like_product_file(db).unwrap_or(false))
    }

    /// The warning the original gave after a File menu command while a
    /// database with SAMPLE in its name was open in a registered copy.
    #[must_use]
    pub fn sample_database_warning(&self) -> Option<String> {
        let database = self.window.database.as_ref()?;
        (self.window.registered && self.db.is_some())
            .then(|| window::sample_database_warning(&database.path))
            .flatten()
    }
    /// File, Close Database: closes it, remembers it as the last one
    /// used, and puts the last ten back on the File menu.
    pub fn close_database(&mut self) {
        let Some(database) = self.window.database.take() else {
            return;
        };
        self.db = None;
        self.window.status = window::closed_status(&database.path);
        self.window.closed_one = true;
        recent::remember(&mut self.settings, &database.path);
        self.window.recent = recent::list(&self.settings);
        self.save_settings();
    }

    /// File, Backup Database.
    ///
    /// # Errors
    ///
    /// Fails with what to tell the user.
    pub fn backup(&mut self, to: &Path, now: NaiveDateTime) -> files::Result<files::Backup> {
        let (Some(db), Some(database)) = (&self.db, self.database_path()) else {
            return Err(files::Error::NotFound(String::new()));
        };
        let done = files::backup(db, &database, to, now)?;
        self.remember_folder(Folder::Backup, to);
        self.save_settings();
        Ok(done)
    }

    /// File, Restore Backup: builds the new database and remembers it as
    /// the one to open at the next start. The program closes afterwards.
    ///
    /// # Errors
    ///
    /// Fails with what to tell the user.
    pub fn restore(&mut self, from: &Path, to: &Path) -> files::Result<()> {
        "Restoring Database...".clone_into(&mut self.window.status);
        files::restore(from, to)?;
        "Restore Complete".clone_into(&mut self.window.status);
        // The original closed the open database here without adding it
        // to the last ten: only the restored one is remembered.
        self.window.database = None;
        self.db = None;
        let restored = to.display().to_string();
        recent::remember(&mut self.settings, &restored);
        self.last_database = Some(restored);
        self.remember_folder(Folder::RestoreFrom, from);
        self.remember_folder(Folder::RestoreTo, to);
        self.save_settings();
        Ok(())
    }

    /// Next Campaign or Previous Campaign. Nothing changes at campaign
    /// 30 or campaign 1.
    ///
    /// # Errors
    ///
    /// Fails when the database cannot be written.
    pub fn step_campaign(&mut self, forward: bool) -> files::Result<()> {
        if let (Some(db), Some(database)) = (&self.db, &mut self.window.database) {
            av4_core::db::step_campaign(db, forward)?;
            database.campaign = av4_core::db::current_campaign(db)?;
        }
        Ok(())
    }

    /// Picks one of the three "Backup Options".
    pub fn set_backup(&mut self, choice: BackupChoice) {
        self.window.backup = choice;
    }

    /// Ticks or clears "Compact DB on Exit".
    pub fn set_compact_on_exit(&mut self, ticked: bool) {
        self.window.compact_on_exit = ticked;
    }

    /// Exit: saves the backup choice, the tick box and the last database
    /// used, closes the database, clears out set-aside backups more than a
    /// month old, makes the backup on exit when the choice is Auto, and
    /// marks the program as closed properly. Returns anything that went
    /// wrong, to tell the user. With the choice on Manual the Backup
    /// window is the screen's to show, before this.
    pub fn shut_down(&mut self, now: NaiveDateTime) -> Vec<String> {
        let mut problems = Vec::new();
        for choice in BACKUP_CHOICES {
            let chosen = if choice == self.window.backup {
                "True"
            } else {
                "False"
            };
            self.settings
                .set(settings::MAIN, backup_key(choice), chosen);
        }
        self.settings
            .set_ticked(COMPACT_TICK, self.window.compact_on_exit);
        if let Some(database) = self.last_database.clone() {
            recent::remember(&mut self.settings, &database);
        }
        self.window.database = None;
        self.db = None;
        self.settings
            .set(settings::PROGRAM_STATUS, LAST_STATUS, ENDED_OK);
        if let Some(database) = self.last_database.as_deref().map(Path::new) {
            if let Some(folder) = database.parent() {
                // A folder that cannot be listed has nothing to clear out.
                let _ = files::delete_old_archives(folder, now);
            }
            if self.window.backup == BackupChoice::Auto
                && let Err(error) = files::backup_on_exit(database, now)
            {
                problems.push(error.to_string());
            }
        }
        if let Err(error) = self.try_save_settings() {
            problems.push(error.to_string());
        }
        problems
    }

    fn try_save_settings(&self) -> std::io::Result<()> {
        match &self.settings_file {
            Some(file) => disk::write_settings(file, &self.settings.text()),
            None => Ok(()),
        }
    }

    fn save_settings(&self) {
        // Settings are a convenience; the original carried on without
        // them too. Exit reports a failure to save.
        let _ = self.try_save_settings();
    }
}
