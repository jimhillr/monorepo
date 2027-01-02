//! Opening a database of the original: the questions, the new database
//! beside the old one, and what is said afterwards. The old databases are
//! made up, in the original's own file format.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;
#[path = "../../import/tests/common/mod.rs"]
mod old_files;

use std::path::{Path, PathBuf};

use av4_desktop::app::App;
use av4_desktop::files::{self, Error};
use av4_desktop::upgrade::{self, OldDatabase};
use common::{customers, file, folder};
use old_files::made_up::MadeUp;
use tempfile::TempDir;

/// A made-up old database at a layout, in the folder.
fn old_database(folder: &TempDir, layout: i64) -> PathBuf {
    let path = file(folder, "MapleStreet.AV4DB");
    std::fs::write(&path, MadeUp::at(layout).bytes()).unwrap();
    path
}

fn names_in(folder: &TempDir) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn avf_007_an_old_database_is_brought_into_a_new_one_beside_it() {
    let folder = folder();
    let old = old_database(&folder, 13);
    let before = std::fs::read(&old).unwrap();
    let mut app = App::load(None);
    assert!(matches!(app.open_database(&old), Err(Error::Legacy(_))));

    let new = upgrade::new_path(&old);
    assert_eq!(new, file(&folder, "MapleStreet_V6.AV4DB"));
    let report = OldDatabase::read(&old)
        .unwrap()
        .bring_into(&new, false)
        .unwrap();

    app.open_database(&new).unwrap();
    assert_eq!(app.window.database.as_ref().unwrap().campaign.year, 2006);
    assert_eq!(
        customers(&new),
        ["Person 1", "Person 2", "Person 3", "Person 4"]
    );
    assert_eq!(report.customers_checked, 3);
    assert_eq!(std::fs::read(&old).unwrap(), before, "the old file changed");
    assert_eq!(
        names_in(&folder),
        ["MapleStreet.AV4DB", "MapleStreet_V6.AV4DB"],
        "a work file was left behind"
    );
}

#[test]
fn avf_007_the_question_names_both_databases() {
    assert_eq!(
        upgrade::question(Path::new("Old.AV4DB"), Path::new("Old_V6.AV4DB")),
        "Your Database Old.AV4DB requires upgrading to utilize the new features.  This may take several minutes.\r\n\r\nYour old database will not be changed. Your customers, orders, payments and products will be copied into a new database:\r\n\r\nOld_V6.AV4DB"
    );
}

#[test]
fn avf_007_a_new_name_is_never_one_that_is_taken() {
    let folder = folder();
    let old = file(&folder, "Maple.2007.MDB");
    std::fs::write(file(&folder, "Maple.2007_V6.AV4DB"), "").unwrap();
    std::fs::write(file(&folder, "Maple.2007_V6_2.AV4DB"), "").unwrap();
    assert_eq!(
        upgrade::new_path(&old),
        file(&folder, "Maple.2007_V6_3.AV4DB")
    );
}

#[test]
fn avf_007_prices_are_asked_about_only_before_layout_6() {
    let folder = folder();
    for (layout, asks) in [(2, true), (5, true), (6, false), (13, false)] {
        let old = old_database(&folder, layout);
        assert_eq!(
            OldDatabase::read(&old).unwrap().asks_about_prices(),
            asks,
            "layout {layout}"
        );
    }
}

#[test]
fn avf_007_the_answer_about_prices_is_kept() {
    let folder = folder();
    let old = old_database(&folder, 5);
    for (zero, note) in [
        (
            false,
            "The baseline products prices has been set to the price currently on file.",
        ),
        (true, "The baseline products prices have been set to zero."),
    ] {
        let new = upgrade::new_path(&old);
        let report = OldDatabase::read(&old)
            .unwrap()
            .bring_into(&new, zero)
            .unwrap();
        assert!(upgrade::report_message(&report, &old, &new).contains(note));
    }
}

#[test]
fn avf_007_the_report_says_what_was_copied() {
    let folder = folder();
    let old = old_database(&folder, 12);
    let new = upgrade::new_path(&old);
    let mut report = OldDatabase::read(&old)
        .unwrap()
        .bring_into(&new, false)
        .unwrap();
    let message = upgrade::report_message(&report, &old, &new);
    for words in [
        "Upgrade Complete.",
        &new.display().to_string(),
        "Your old database was not changed:",
        "Card details were on file for 2 customer(s).",
        " Customers 4, ",
        " in the old database)",
        "Your old database kept payments with the orders.",
        "Checked against the old database: ",
    ] {
        assert!(message.contains(words), "{words:?} is not in {message}");
    }
    assert!(!message.contains("left out because"));
    assert!(!message.contains("Person"), "a customer's name is shown");

    report.duplicate_order_rows = 2;
    report.payments_renumbered = 1;
    let message = upgrade::report_message(&report, &old, &new);
    assert!(message.contains("Order rows left out because they were in the file twice: 2\r\n"));
    assert!(message.contains("Payments given a new number because two had the same one: 1\r\n"));
}

#[test]
fn avf_007_a_refused_database_leaves_nothing_behind() {
    let folder = folder();
    let old = file(&folder, "MapleStreet.AV4DB");
    let mut later = MadeUp::at(13);
    later.state_layout(Some(99));
    std::fs::write(&old, later.bytes()).unwrap();

    let refused = OldDatabase::read(&old).unwrap_err().to_string();
    assert!(
        refused.starts_with("Your current database was created with a later version of AV4."),
        "{refused}"
    );
    assert_eq!(names_in(&folder), ["MapleStreet.AV4DB"]);
}

#[test]
fn avf_007_a_file_that_is_there_is_not_written_over() {
    let folder = folder();
    let old = old_database(&folder, 13);
    let taken = file(&folder, "Taken.AV4DB");
    std::fs::write(&taken, "something else").unwrap();
    let refused = OldDatabase::read(&old).unwrap().bring_into(&taken, false);
    assert!(matches!(refused, Err(Error::AlreadyThere(_))));
    assert_eq!(std::fs::read(&taken).unwrap(), b"something else");
}

#[test]
fn avf_007_a_work_file_left_by_a_stopped_import_is_no_obstacle() {
    let folder = folder();
    let old = old_database(&folder, 13);
    let new = upgrade::new_path(&old);
    let work = new.with_extension(files::ARCHIVE_EXTENSION);
    std::fs::write(&work, "half of a database").unwrap();
    OldDatabase::read(&old)
        .unwrap()
        .bring_into(&new, false)
        .unwrap();
    assert_eq!(customers(&new).len(), 4);
    assert!(!work.exists());
}

#[test]
fn avf_007_an_old_database_opened_at_the_start_waits_for_the_question() {
    let folder = folder();
    let old = old_database(&folder, 13);
    let mut app = App::load(None);
    app.start_with(Some(&old)).unwrap();
    assert_eq!(app.start(true), Vec::<String>::new());
    assert_eq!(app.take_old_database(), Some(old));
    assert_eq!(app.take_old_database(), None);
    assert!(!app.is_open());
}

#[test]
fn avf_007_the_status_bar_says_when_an_import_is_running() {
    let mut app = App::load(None);
    app.set_working(Some(upgrade::WORKING_STATUS));
    assert!(app.working);
    assert_eq!(
        app.window.status,
        "Upgrading database, this may take several minutes..."
    );
    app.set_working(None);
    assert!(!app.working);
    assert_eq!(app.window.status, "");
}
