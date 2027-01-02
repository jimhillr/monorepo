//! The database files behind the File menu: New, Open, Backup and
//! Restore, and the backup made on exit.
//!
//! Ported from `Ms_New_Database`, `Ms_Open_Database` and `Ms_Shutdown` in
//! `Av4_Main.Frm`, `Gfi_Backup_DB`, `Gfi_Restore_DB`, `gValidDatabaseName`,
//! `Gfs_GetFileDateTime` and `gs_Delete_Archives` in `Av4_Common.bas`, and
//! `Gs_Backup_Database_Auto` in `Av4_Load.bas`.
//!
//! The original copied a database by asking the Jet engine to compact it
//! into a new file. SQLite's `VACUUM INTO` is the same thing: a clean,
//! complete copy written while the original stays as it was.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Datelike, Days, Local, NaiveDate, NaiveDateTime};
use rusqlite::{Connection, OpenFlags};

use crate::{clock, disk};

/// The ending of a database file's name.
pub const EXTENSION: &str = "AV4DB";
/// The ending of a backup that was set aside when a newer one replaced it.
pub const ARCHIVE_EXTENSION: &str = "AV4WK";
/// The ending of a backup made on exit.
pub const EXIT_BACKUP_EXTENSION: &str = "AV4BK";
/// The name the New Database window starts with.
pub const NEW_DATABASE_NAME: &str = "CustomerOrderDB.AV4DB";

/// What can go wrong with a database file. Where the original had words
/// for it, these are the original's words.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The name is one the program keeps for backups and work files.
    #[error("File {0} can not be opened as a database, please use File/Restore.")]
    BackupName(String),
    /// The name is a product file's.
    #[error(
        "Product Database File {0} can not be opened as a database, please use Main Menu/Utilities/Import."
    )]
    ProductFileName(String),
    /// The name is a zip file's.
    #[error("Zip files can not be opened as a database.")]
    Zip,
    /// There is no such file.
    #[error("{0} Not Found.\r\nPlease use File/Open to open an existing database.")]
    NotFound(String),
    /// A file of that name is already there.
    #[error("{0} already exists. Please choose a different name.")]
    AlreadyThere(String),
    /// The file is one the original program made, which has to be brought
    /// over before this program can open it.
    #[error(
        "{0} was made by an earlier version of AV4 and has to be brought into a new database before it can be opened."
    )]
    Legacy(String),
    /// The file is not a database at all.
    #[error("{0} is not an AV4 database.")]
    NotADatabase(String),
    /// The file has none of a customer database's tables.
    #[error(
        "This database appears to be a product import database.  This database should be imported by Utilities/Product Import and not opened directly as a customer order database."
    )]
    ProductImport,
    /// Restore was given the name of a file that is already there.
    #[error(
        "Restore To Database Already Exists.\r\nYou must restore to a NEW Database name.\r\nThis is to protect any existing data from accidental destruction."
    )]
    RestoreTargetThere,
    /// Backup was pointed at the database itself.
    #[error("Cannot backup to same name as currently open database.")]
    BackupOntoItself,
    /// Restore was given the backup's own name for the new database.
    #[error("New database name must be different from the backup name.")]
    RestoreOntoItself,
    /// The rules core refused the database.
    #[error("{0}")]
    Database(#[from] av4_core::db::Error),
    /// SQLite refused something.
    #[error("the database could not be read or written: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// A database of the original could not be brought over.
    #[error("{0}")]
    Import(#[from] av4_import::Error),
    /// The disk refused something.
    #[error("the file could not be read or written: {0}")]
    Disk(#[from] std::io::Error),
}

/// A result from a database file.
pub type Result<T> = std::result::Result<T, Error>;

/// Checks a name before it is created or opened as a working database:
/// the names the program keeps for backups, work files and product files
/// are refused, so a backup is not opened and changed by mistake.
///
/// # Errors
///
/// Fails with the original's message for the kind of name.
pub fn check_name(path: &Path) -> Result<()> {
    let shown = path.display().to_string();
    let upper = shown.to_uppercase();
    for kept in [
        "BKAV4DB.MDB",
        "BKAV4DB.AV4DB",
        "AV4_BACK.MDB",
        "AV4_BACK.AV4DB",
        "AV4_TEMP.MDB",
        "AV4_TEMP.AV4DB",
    ] {
        if upper.contains(kept) {
            return Err(Error::BackupName(kept.to_owned()));
        }
    }
    if [".AV4WK", ".AV4BK", "_BACKUP"]
        .iter()
        .any(|kept| upper.contains(kept))
    {
        return Err(Error::BackupName(upper));
    }
    if upper.contains(".AV4PD") {
        return Err(Error::ProductFileName(upper));
    }
    if upper.contains(".ZIP") {
        return Err(Error::Zip);
    }
    Ok(())
}

/// Whether the name puts the database on the desktop, which the original
/// warned against before creating one.
#[must_use]
pub fn is_on_desktop(path: &Path) -> bool {
    let upper = path.display().to_string().to_uppercase();
    upper.contains("\\DESKTOP\\") || upper.contains("/DESKTOP/")
}

/// Makes a new database file with every table and the starting values,
/// and opens it.
///
/// # Errors
///
/// Fails when the name is a kept one, a file of that name is already
/// there, or the file cannot be written.
pub fn create(path: &Path, year: u16) -> Result<Connection> {
    check_name(path)?;
    if disk::exists(path) {
        return Err(Error::AlreadyThere(path.display().to_string()));
    }
    let mut db = Connection::open(path)?;
    match av4_core::db::create(&mut db, year) {
        Ok(()) => Ok(db),
        Err(error) => {
            drop(db);
            // A half-made file would only be refused later; best effort.
            let _ = disk::remove(path);
            Err(error.into())
        }
    }
}

/// The kinds of file Open can be shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    /// One of this program's databases.
    Current,
    /// One of the original program's databases (Microsoft Jet).
    Legacy,
    /// Something else.
    Other,
}

/// Tells what kind of file this is from how it starts.
///
/// # Errors
///
/// Fails when the file cannot be read.
pub fn kind(path: &Path) -> Result<FileKind> {
    let start = disk::first_bytes(path, 32)?;
    Ok(if start.starts_with(b"SQLite format 3\0") {
        FileKind::Current
    } else if start.get(4..19) == Some(b"Standard Jet DB") {
        FileKind::Legacy
    } else {
        FileKind::Other
    })
}

/// The tables that make a file a customer database. The original opened
/// a file that had any one of them.
const CUSTOMER_TABLES: [&str; 10] = [
    "orders",
    "customers",
    "comments",
    "dates",
    "earnings",
    "expenses",
    "mileage",
    "notes",
    "options",
    "totals",
];

/// Opens an existing database: checks its name, that it is there, that it
/// is a customer database of a layout this program reads, and gives the
/// current year its campaigns if it has none.
///
/// # Errors
///
/// Fails with the reason, in the original's words where it had them.
pub fn open(path: &Path) -> Result<Connection> {
    check_name(path)?;
    if !disk::exists(path) {
        return Err(Error::NotFound(path.display().to_string()));
    }
    match kind(path)? {
        FileKind::Current => {}
        FileKind::Legacy => return Err(Error::Legacy(path.display().to_string())),
        FileKind::Other => return Err(Error::NotADatabase(path.display().to_string())),
    }
    let mut db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    if !has_customer_tables(&db)? {
        return Err(Error::ProductImport);
    }
    av4_core::db::check_layout(&db)?;
    let year = av4_core::db::current_campaign(&db)?.year;
    av4_core::db::ensure_year(&mut db, year)?;
    Ok(db)
}

fn has_customer_tables(db: &Connection) -> Result<bool> {
    let mut names = db.prepare("SELECT lower(name) FROM sqlite_master WHERE type = 'table'")?;
    let mut rows = names.query([])?;
    while let Some(row) = rows.next()? {
        let name: String = row.get(0)?;
        if CUSTOMER_TABLES.contains(&name.as_str()) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether the database is a product file opened by mistake: its first
/// customer is the marker the product files carry. The original asked
/// before going on.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn looks_like_product_file(db: &Connection) -> Result<bool> {
    let count: i64 = db.query_row(
        "SELECT COUNT(*) FROM customers WHERE number = 1 AND upper(last_name) = 'IMPORT'",
        [],
        |row| row.get(0),
    )?;
    Ok(count == 1)
}

/// A file's name up to its first full stop: `Smith.AV4DB` gives `Smith`.
#[must_use]
pub fn base_name(path: &Path) -> String {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    name.split('.').next().unwrap_or_default().to_owned()
}

/// The name the Backup window starts with: the database's name with
/// `_Backup` added.
#[must_use]
pub fn backup_file_name(database: &Path) -> String {
    format!("{}_Backup.{EXTENSION}", base_name(database))
}

/// The name a backup is set aside under when a newer one takes its
/// place: its own name with full stops turned to underscores, the date
/// and time, and `.AV4WK`. `Smith_Backup.AV4DB` at 9:05:07 on March 6,
/// 2007 becomes `Smith_Backup_AV4DB_20070306090507.AV4WK`.
#[must_use]
pub fn archive_path(backup: &Path, now: NaiveDateTime) -> PathBuf {
    let name = backup
        .file_name()
        .map(|name| name.to_string_lossy().replace('.', "_"))
        .unwrap_or_default();
    backup.with_file_name(format!("{name}_{}.{ARCHIVE_EXTENSION}", clock::stamp(now)))
}

/// Where the backup made on exit goes: beside the database, under its
/// name, the date and time, and `.AV4BK`.
#[must_use]
pub fn exit_backup_path(database: &Path, now: NaiveDateTime) -> PathBuf {
    database.with_file_name(format!(
        "{}_{}.{EXIT_BACKUP_EXTENSION}",
        base_name(database),
        clock::stamp(now)
    ))
}

fn same_file_name(a: &Path, b: &Path) -> bool {
    a.display()
        .to_string()
        .eq_ignore_ascii_case(&b.display().to_string())
}

fn copy_into(db: &Connection, to: &Path) -> Result<()> {
    db.execute("VACUUM INTO ?1", [to.display().to_string()])?;
    Ok(())
}

/// A finished backup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backup {
    /// The backup file.
    pub file: PathBuf,
    /// The name the backup before it was, or would have been, set aside
    /// under.
    pub archive: PathBuf,
}

impl Backup {
    /// What the original said when a backup finished.
    #[must_use]
    pub fn message(&self) -> String {
        format!(
            "{} has been created SUCCESSFULLY!\r\n\r\nYour last backup has been archived to {} and will be retained for 30 days.",
            self.file.display(),
            self.archive.display()
        )
    }
}

/// Backs the open database up to `to`. A backup already there is first
/// set aside under [`archive_path`], not replaced.
///
/// # Errors
///
/// Fails when `to` is the database itself, or a file cannot be written.
pub fn backup(db: &Connection, database: &Path, to: &Path, now: NaiveDateTime) -> Result<Backup> {
    if same_file_name(database, to) {
        return Err(Error::BackupOntoItself);
    }
    let archive = archive_path(to, now);
    if disk::exists(to) {
        disk::rename(to, &archive)?;
    }
    copy_into(db, to)?;
    Ok(Backup {
        file: to.to_owned(),
        archive,
    })
}

/// Makes the backup on exit, beside the database, and says where. The
/// database is read from its file, so it may already be closed.
///
/// # Errors
///
/// Fails when the database is gone or the backup cannot be written.
pub fn backup_on_exit(database: &Path, now: NaiveDateTime) -> Result<PathBuf> {
    if !disk::exists(database) {
        return Err(Error::NotFound(database.display().to_string()));
    }
    let to = exit_backup_path(database, now);
    let db = Connection::open_with_flags(database, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    copy_into(&db, &to)?;
    Ok(to)
}

/// What Restore asks before it starts.
#[must_use]
pub fn restore_question(from: &Path, to: &Path) -> String {
    format!(
        "Restore Backup Database: \r\n\r\n{}\r\n\r\nInto New Database: \r\n\r\n{}\r\n\r\nDo you wish to continue?\r\n\r\n",
        from.display(),
        to.display()
    )
}

/// Builds a new database, `to`, from the backup `from`. Neither the
/// backup nor any database that was open is changed.
///
/// # Errors
///
/// Fails when the two names are the same, `to` is already there, the
/// backup is not one of this program's databases, or a file cannot be
/// written.
pub fn restore(from: &Path, to: &Path) -> Result<()> {
    if same_file_name(from, to) {
        return Err(Error::RestoreOntoItself);
    }
    if !disk::exists(from) {
        return Err(Error::NotFound(from.display().to_string()));
    }
    if disk::exists(to) {
        return Err(Error::RestoreTargetThere);
    }
    match kind(from)? {
        FileKind::Current => {}
        FileKind::Legacy => return Err(Error::Legacy(from.display().to_string())),
        FileKind::Other => return Err(Error::NotADatabase(from.display().to_string())),
    }
    let backup = Connection::open_with_flags(from, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    av4_core::db::check_layout(&backup)?;
    copy_into(&backup, to)
}

/// The day before which a set-aside backup is old enough to delete: the
/// start of the same day of the month before, as the original's
/// `DateSerial(Year(Now), Month(Now) - 1, Day(Now))` worked it out. A day
/// the month before does not have runs on into the next month, so on
/// March 31 the day is March 3 (or March 2 in a leap year), not the end
/// of February.
#[must_use]
pub fn archive_cutoff(now: NaiveDateTime) -> Option<NaiveDateTime> {
    let today = now.date();
    let (year, month) = if today.month() == 1 {
        (today.year() - 1, 12)
    } else {
        (today.year(), today.month() - 1)
    };
    let first = NaiveDate::from_ymd_opt(year, month, 1)?;
    let day = first.checked_add_days(Days::new(u64::from(today.day() - 1)))?;
    day.and_hms_opt(0, 0, 0)
}

/// Deletes the set-aside backups (`.AV4WK`) in a folder that were last
/// written before [`archive_cutoff`], as the original did each time it
/// closed. Returns the files it deleted. A file that cannot be deleted
/// is left for next time.
///
/// # Errors
///
/// Fails when the folder cannot be read.
pub fn delete_old_archives(folder: &Path, now: NaiveDateTime) -> Result<Vec<PathBuf>> {
    let Some(cutoff) = archive_cutoff(now) else {
        return Ok(Vec::new());
    };
    let mut deleted = Vec::new();
    for (path, written) in disk::files_ending(folder, ARCHIVE_EXTENSION)? {
        let written = DateTime::<Local>::from(written).naive_local();
        if written < cutoff && disk::remove(&path).is_ok() {
            deleted.push(path);
        }
    }
    Ok(deleted)
}
