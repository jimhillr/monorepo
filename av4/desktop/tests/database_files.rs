//! New, Open, Backup and Restore on real files in a throwaway folder,
//! checked against `Ms_New_Database`, `Ms_Open_Database`, `Gfi_Backup_DB`,
//! `Gfi_Restore_DB`, `gValidDatabaseName` and `gs_Delete_Archives` of the
//! original. Every customer here is made up.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::path::Path;

use av4_desktop::app::App;
use av4_desktop::files::{self, Error};
use av4_desktop::layout::BackupChoice;
use av4_desktop::recent;
use av4_desktop::settings::Settings;
use av4_desktop::window;
use common::{add_customer, at, customers, file, folder, morning, new_database};

#[test]
fn avf_008_backup_writes_the_database_under_its_name_with_backup_added() {
    let folder = folder();
    let database = new_database(&folder);
    add_customer(&database, "Example");
    assert_eq!(
        files::backup_file_name(&database),
        "MapleStreet_Backup.AV4DB"
    );

    let mut app = App::load(None);
    app.open_database(&database).unwrap();
    let to = file(&folder, "MapleStreet_Backup.AV4DB");
    let done = app.backup(&to, morning()).unwrap();

    assert_eq!(done.file, to);
    assert_eq!(customers(&to), ["Example"]);
    assert!(app.is_open(), "the database stays open after a backup");
    assert_eq!(
        done.message(),
        format!(
            "{} has been created SUCCESSFULLY!\r\n\r\nYour last backup has been archived to {} and will be retained for 30 days.",
            to.display(),
            file(&folder, "MapleStreet_Backup_AV4DB_20070306090507.AV4WK").display()
        )
    );
}

#[test]
fn avf_008_a_backup_already_there_is_set_aside_not_replaced() {
    let folder = folder();
    let database = new_database(&folder);
    add_customer(&database, "First");
    let mut app = App::load(None);
    app.open_database(&database).unwrap();
    let to = file(&folder, "MapleStreet_Backup.AV4DB");
    app.backup(&to, morning()).unwrap();

    app.close_database();
    add_customer(&database, "Second");
    app.open_database(&database).unwrap();
    let later = at(2007, 3, 7, 18, 30, 0);
    let done = app.backup(&to, later).unwrap();

    let archive = file(&folder, "MapleStreet_Backup_AV4DB_20070307183000.AV4WK");
    assert_eq!(done.archive, archive);
    assert_eq!(customers(&archive), ["First"], "yesterday's backup is kept");
    assert_eq!(customers(&to), ["First", "Second"]);
}

#[test]
fn avf_008_set_aside_backups_are_cleared_out_after_a_month() {
    let folder = folder();
    let old = file(&folder, "MapleStreet_Backup_AV4DB_20070101090000.AV4WK");
    let working = file(&folder, "MapleStreet.AV4DB");
    std::fs::write(&old, b"old").unwrap();
    std::fs::write(&working, b"working").unwrap();

    // The files were written just now. A day on, nothing is old enough.
    let tomorrow = chrono::Local::now().naive_local() + chrono::Days::new(1);
    assert!(
        files::delete_old_archives(folder.path(), tomorrow)
            .unwrap()
            .is_empty()
    );
    assert!(old.exists());

    // Five weeks on, the set-aside backup goes and nothing else does.
    let later = chrono::Local::now().naive_local() + chrono::Days::new(35);
    assert_eq!(
        files::delete_old_archives(folder.path(), later).unwrap(),
        [old.clone()]
    );
    assert!(!old.exists());
    assert!(working.exists());
}

#[test]
fn avf_008_backup_refuses_the_databases_own_name() {
    let folder = folder();
    let database = new_database(&folder);
    let mut app = App::load(None);
    app.open_database(&database).unwrap();
    let shouted = file(&folder, "MAPLESTREET.av4db");
    let error = app.backup(&shouted, morning()).unwrap_err();
    assert_eq!(
        error.to_string(),
        "Cannot backup to same name as currently open database."
    );
}

#[test]
fn avf_008_restore_builds_a_new_database_and_leaves_the_others_alone() {
    let folder = folder();
    let database = new_database(&folder);
    add_customer(&database, "Before");
    let mut app = App::load(None);
    app.open_database(&database).unwrap();
    let backup = file(&folder, "MapleStreet_Backup.AV4DB");
    app.backup(&backup, morning()).unwrap();
    app.close_database();
    add_customer(&database, "After");

    let restored = file(&folder, "Restored.AV4DB");
    assert_eq!(
        files::restore_question(&backup, &restored),
        format!(
            "Restore Backup Database: \r\n\r\n{}\r\n\r\nInto New Database: \r\n\r\n{}\r\n\r\nDo you wish to continue?\r\n\r\n",
            backup.display(),
            restored.display()
        )
    );
    app.open_database(&database).unwrap();
    app.restore(&backup, &restored).unwrap();

    assert_eq!(customers(&restored), ["Before"]);
    assert_eq!(
        customers(&database),
        ["Before", "After"],
        "the open one is not changed"
    );
    assert_eq!(customers(&backup), ["Before"], "the backup is not changed");
    assert!(!app.is_open(), "the program closes after a restore");
    assert_eq!(app.window.status, "Restore Complete");
}

#[test]
fn avf_008_the_program_starts_on_the_restored_database() {
    let folder = folder();
    let settings = file(&folder, "AV4.INI");
    let database = new_database(&folder);
    let backup = file(&folder, "MapleStreet_Backup.AV4DB");
    let restored = file(&folder, "Restored.AV4DB");

    let mut app = App::load(Some(settings.clone()));
    app.open_database(&database).unwrap();
    app.backup(&backup, morning()).unwrap();
    app.restore(&backup, &restored).unwrap();
    app.shut_down(morning());

    let mut again = App::load(Some(settings));
    assert_eq!(again.start(true), Vec::<String>::new());
    assert_eq!(again.database_path().unwrap(), restored);
}

#[test]
fn avf_008_restore_refuses_the_backups_own_name_and_an_existing_database() {
    let folder = folder();
    let database = new_database(&folder);
    let mut app = App::load(None);
    app.open_database(&database).unwrap();
    let backup = file(&folder, "MapleStreet_Backup.AV4DB");
    app.backup(&backup, morning()).unwrap();

    assert_eq!(
        files::restore(&backup, &backup).unwrap_err().to_string(),
        "New database name must be different from the backup name."
    );
    assert_eq!(
        files::restore(&backup, &database).unwrap_err().to_string(),
        "Restore To Database Already Exists.\r\nYou must restore to a NEW Database name.\r\nThis is to protect any existing data from accidental destruction."
    );
    assert_eq!(customers(&database), Vec::<String>::new());
}

#[test]
fn avf_008_a_backup_cannot_be_opened_as_a_working_database() {
    let folder = folder();
    let database = new_database(&folder);
    let mut app = App::load(None);
    app.open_database(&database).unwrap();
    let backup = file(&folder, "MapleStreet_Backup.AV4DB");
    app.backup(&backup, morning()).unwrap();
    let on_exit = files::backup_on_exit(&database, morning()).unwrap();
    assert_eq!(on_exit, file(&folder, "MapleStreet_20070306090507.AV4BK"));
    app.close_database();

    for kept in [backup.as_path(), on_exit.as_path()] {
        let error = app.open_database(kept).unwrap_err();
        assert_eq!(
            error.to_string(),
            format!(
                "File {} can not be opened as a database, please use File/Restore.",
                kept.display().to_string().to_uppercase()
            )
        );
        assert!(!app.is_open());
    }
    for kept in [
        "BKAV4DB.MDB",
        "bkav4db.av4db",
        "AV4_BACK.MDB",
        "Av4_Back.AV4DB",
        "AV4_TEMP.MDB",
        "AV4_TEMP.AV4DB",
        "Smith_AV4DB_20070306090507.AV4WK",
    ] {
        assert!(
            matches!(
                files::check_name(Path::new(kept)),
                Err(Error::BackupName(_))
            ),
            "{kept}"
        );
    }
    assert!(files::check_name(Path::new("Smith.AV4DB")).is_ok());
    assert_eq!(
        files::check_name(Path::new("Smith.zip"))
            .unwrap_err()
            .to_string(),
        "Zip files can not be opened as a database."
    );
}

#[test]
fn avf_008_a_set_aside_backup_is_old_from_the_same_day_a_month_before() {
    // The start of the day, whatever the time now.
    assert_eq!(
        files::archive_cutoff(at(2007, 3, 6, 9, 5, 7)),
        Some(at(2007, 2, 6, 0, 0, 0))
    );
    // January looks back to December of the year before.
    assert_eq!(
        files::archive_cutoff(at(2007, 1, 15, 23, 0, 0)),
        Some(at(2006, 12, 15, 0, 0, 0))
    );
    // February 2007 has no 31st: the day runs on into March.
    assert_eq!(
        files::archive_cutoff(at(2007, 3, 31, 12, 0, 0)),
        Some(at(2007, 3, 3, 0, 0, 0))
    );
    assert_eq!(
        files::archive_cutoff(at(2008, 3, 31, 12, 0, 0)),
        Some(at(2008, 3, 2, 0, 0, 0))
    );
}

#[test]
fn avf_008_backup_on_exit_is_made_only_when_the_choice_is_auto() {
    let folder = folder();
    let database = new_database(&folder);
    let on_exit = file(&folder, "MapleStreet_20070306090507.AV4BK");

    for choice in [BackupChoice::None, BackupChoice::Manual] {
        let mut app = App::load(None);
        app.open_database(&database).unwrap();
        app.set_backup(choice);
        assert_eq!(app.shut_down(morning()), Vec::<String>::new());
        assert!(!on_exit.exists(), "{choice:?}");
    }

    let mut app = App::load(None);
    app.open_database(&database).unwrap();
    add_customer(&database, "Example");
    app.set_backup(BackupChoice::Auto);
    assert_eq!(app.shut_down(morning()), Vec::<String>::new());
    assert_eq!(customers(&on_exit), ["Example"]);
}

#[test]
fn avf_109_a_new_database_is_made_opened_and_ready() {
    let folder = folder();
    let path = file(&folder, "CustomerOrderDB.AV4DB");
    assert_eq!(files::NEW_DATABASE_NAME, "CustomerOrderDB.AV4DB");
    let mut app = App::load(None);
    app.new_database(&path, morning()).unwrap();

    assert!(app.is_open());
    assert_eq!(
        app.window.title("5.8.30"),
        "AV4  (Campaign 1 For 2007) - Version 5.8.30 Evaluation",
        "a new database starts in campaign 1 of this year"
    );
    assert_eq!(files::kind(&path).unwrap(), files::FileKind::Current);
}

#[test]
fn avf_109_new_never_replaces_a_database_that_is_there() {
    let folder = folder();
    let database = new_database(&folder);
    add_customer(&database, "Example");
    let mut app = App::load(None);
    assert!(matches!(
        app.new_database(&database, morning()),
        Err(Error::AlreadyThere(_))
    ));
    assert_eq!(customers(&database), ["Example"]);
    assert!(!app.is_open());
}

#[test]
fn avf_109_new_refuses_a_name_kept_for_backups() {
    let folder = folder();
    let mut app = App::load(None);
    let path = file(&folder, "Smith_Backup.AV4DB");
    assert!(matches!(
        app.new_database(&path, morning()),
        Err(Error::BackupName(_))
    ));
    assert!(!path.exists());
}

#[test]
fn avf_109_a_database_on_the_desktop_is_asked_about() {
    assert!(files::is_on_desktop(Path::new(
        r"C:\Users\Pat\Desktop\Smith.AV4DB"
    )));
    assert!(!files::is_on_desktop(Path::new(
        r"C:\Users\Pat\Documents\Smith.AV4DB"
    )));
    assert!(!files::is_on_desktop(Path::new(
        r"C:\Users\Pat\Documents\Desktop.AV4DB"
    )));
}

#[test]
fn avf_109_open_says_when_the_file_is_not_there() {
    let folder = folder();
    let missing = file(&folder, "Gone.AV4DB");
    let mut app = App::load(None);
    assert_eq!(
        app.open_database(&missing).unwrap_err().to_string(),
        format!(
            "{} Not Found.\r\nPlease use File/Open to open an existing database.",
            missing.display()
        )
    );
}

#[test]
fn avf_109_open_refuses_what_is_not_a_customer_database() {
    let folder = folder();
    let mut app = App::load(None);

    let letter = file(&folder, "Letter.AV4DB");
    std::fs::write(&letter, b"Dear Pat, thank you for your order.").unwrap();
    assert!(matches!(
        app.open_database(&letter),
        Err(Error::NotADatabase(_))
    ));

    // How a database made by the original program starts.
    let old = file(&folder, "Old.AV4DB");
    let mut start = vec![0, 1, 0, 0];
    start.extend_from_slice(b"Standard Jet DB\0");
    std::fs::write(&old, start).unwrap();
    assert!(matches!(app.open_database(&old), Err(Error::Legacy(_))));

    let products = file(&folder, "Products.AV4DB");
    rusqlite::Connection::open(&products)
        .unwrap()
        .execute_batch("CREATE TABLE products (number INTEGER)")
        .unwrap();
    assert_eq!(
        app.open_database(&products).unwrap_err().to_string(),
        "This database appears to be a product import database.  This database should be imported by Utilities/Product Import and not opened directly as a customer order database."
    );

    assert!(matches!(
        files::check_name(Path::new("Campaign05.AV4PD")),
        Err(Error::ProductFileName(_))
    ));
    assert!(!app.is_open());
}

#[test]
fn avf_109_a_product_file_opened_by_mistake_is_asked_about() {
    let folder = folder();
    let database = new_database(&folder);
    let mut app = App::load(None);
    app.open_database(&database).unwrap();
    assert!(!app.looks_like_product_file());
    app.close_database();

    // Product files carry a first customer named IMPORT as their marker.
    add_customer(&database, "Import");
    app.open_database(&database).unwrap();
    assert!(app.looks_like_product_file());
}

#[test]
fn avf_109_a_database_from_a_newer_version_is_refused() {
    let folder = folder();
    let database = new_database(&folder);
    rusqlite::Connection::open(&database)
        .unwrap()
        .execute("UPDATE database_version SET version = version + 1", [])
        .unwrap();
    let mut app = App::load(None);
    assert!(matches!(
        app.open_database(&database),
        Err(Error::Database(_))
    ));
    assert!(!app.is_open());
}

#[test]
fn avf_008_restore_does_not_put_the_open_database_on_the_file_menu() {
    let folder = folder();
    let settings = file(&folder, "AV4.INI");
    let database = new_database(&folder);
    let backup = file(&folder, "MapleStreet_Backup.AV4DB");
    let restored = file(&folder, "Restored.AV4DB");

    let mut app = App::load(Some(settings.clone()));
    app.open_database(&database).unwrap();
    let before = recent::list(&Settings::parse(
        &std::fs::read_to_string(&settings).unwrap_or_default(),
    ));
    app.backup(&backup, morning()).unwrap();
    app.restore(&backup, &restored).unwrap();

    let after = recent::list(&Settings::parse(
        &std::fs::read_to_string(&settings).unwrap(),
    ));
    let restored_name = restored.display().to_string();
    let others: Vec<&String> = after
        .iter()
        .filter(|name| !name.eq_ignore_ascii_case(&restored_name))
        .collect();
    assert_eq!(others, before.iter().collect::<Vec<_>>());
    assert!(
        after
            .iter()
            .any(|name| name.eq_ignore_ascii_case(&restored_name))
    );
}

#[test]
fn avf_109_a_registered_copy_warns_about_the_sample_database() {
    assert_eq!(
        window::sample_database_warning(r"C:\Data\My Sample.av4db").unwrap(),
        "Warning: The current database may be the Sample DB.\r\nUse File/Close, File/New Database to create a new database for your customers/orders.\r\n\r\nC:\\DATA\\MY SAMPLE.AV4DB"
    );
    assert_eq!(
        window::sample_database_warning(r"C:\Data\Smith.AV4DB"),
        None
    );

    let folder = folder();
    let database = file(&folder, "Sample.AV4DB");
    let mut app = App::load(None);
    app.new_database(&database, morning()).unwrap();
    assert_eq!(app.sample_database_warning(), None, "not registered");
    app.window.registered = true;
    assert!(app.sample_database_warning().is_some());
    app.close_database();
    assert_eq!(app.sample_database_warning(), None, "nothing open");
}
