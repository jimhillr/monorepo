//! Starting by double-clicking a database, and a second copy.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::ffi::OsString;
use std::path::Path;

use av4_desktop::app::App;
use av4_desktop::{disk, start_up};
use common::{file, folder, morning, new_database};

fn asked_for(arguments: &[&str]) -> Option<String> {
    start_up::database_asked_for(arguments.iter().map(OsString::from))
        .map(|path| path.display().to_string())
}

#[test]
fn avf_108_a_double_clicked_database_is_read_from_the_command_line() {
    let folder = folder();
    let path = file(&folder, "Maple Street.AV4DB").display().to_string();
    assert_eq!(asked_for(&[]), None);
    assert_eq!(asked_for(&[""]), None);
    assert_eq!(asked_for(&["--verbose"]), None);
    assert_eq!(asked_for(&[&path]), Some(path.clone()));
    assert_eq!(asked_for(&["AutoStart", &path]), Some(path));
    let here = asked_for(&["Maple.AV4DB"]).unwrap();
    assert!(Path::new(&here).is_absolute(), "{here}");
}

#[test]
fn avf_108_a_double_clicked_database_is_asked_about_first() {
    assert_eq!(
        start_up::double_click_question(Path::new("Maple.AV4DB")),
        "AV4 was launched by double clicking a DATABASE file.\r\n\r\nThis will open: \r\n\r\nMaple.AV4DB\r\n\r\nThis may ==NOT== be your last used Database!\r\n\r\nDo You Wish to Continue?"
    );
}

#[test]
fn avf_108_a_double_clicked_database_opens_instead_of_the_last_one() {
    let folder = folder();
    let settings = file(&folder, "AV4.INI");
    let last = new_database(&folder);
    let mut first = App::load(Some(settings.clone()));
    first.open_database(&last).unwrap();
    first.shut_down(morning());
    let clicked = file(&folder, "Clicked.AV4DB");
    std::fs::copy(&last, &clicked).unwrap();

    let mut yes = App::load(Some(settings.clone()));
    yes.start_with(Some(&clicked)).unwrap();
    assert_eq!(yes.start(true), Vec::<String>::new());
    assert_eq!(yes.database_path(), Some(clicked.clone()));
    yes.shut_down(morning());

    // Anything but Yes opens nothing, not the last one either, and the
    // last one is still remembered.
    let mut no = App::load(Some(settings.clone()));
    no.start_with(None).unwrap();
    assert_eq!(no.start(true).len(), 1);
    assert!(!no.is_open());
    no.shut_down(morning());
    let mut next = App::load(Some(settings));
    next.start(true);
    assert_eq!(next.database_path(), Some(clicked));
}

#[test]
fn avf_109_a_double_clicked_backup_is_refused() {
    let folder = folder();
    let mut app = App::load(None);
    let refused = app.start_with(Some(&file(&folder, "Maple_Backup.AV4DB")));
    assert!(
        refused
            .unwrap_err()
            .to_string()
            .ends_with("can not be opened as a database, please use File/Restore.")
    );
    app.start(true);
    assert!(!app.is_open());
}

#[test]
fn a_second_copy_finds_the_first_one_running() {
    let folder = folder();
    let lock = start_up::lock_file(&folder.path().join("AV4").join("AV4.INI"));
    let first = disk::only_copy(&lock).unwrap();
    assert!(first.is_some());
    assert!(disk::only_copy(&lock).unwrap().is_none());
    drop(first);
    assert!(disk::only_copy(&lock).unwrap().is_some());
}
