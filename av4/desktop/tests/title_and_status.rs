//! The title bar, the date and time strip and the status bar, checked
//! against `Gfs_Title`, `Timer1_Timer` and the `Ms_..._Database` routines
//! of the original.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_desktop::app::App;
use av4_desktop::window::MainWindow;
use common::{at, drawn, folder, morning, new_database, open_window, words};

#[test]
fn avf_012_the_title_bar_names_the_campaign_year_and_version() {
    let mut window = open_window();
    assert_eq!(
        window.title("5.8.30"),
        "AV4  (Campaign 5 For 2007) - Version 5.8.30 Evaluation"
    );
    window.registered = true;
    assert_eq!(
        window.title("5.8.30"),
        "AV4  (Campaign 5 For 2007) - Version 5.8.30 Registered"
    );
}

#[test]
fn avf_012_with_no_campaign_the_title_is_only_the_standing() {
    let mut window = MainWindow::default();
    assert_eq!(window.title("5.8.30").trim(), "Evaluation");
    window.registered = true;
    assert_eq!(window.title("5.8.30").trim(), "Registered");
}

#[test]
fn avf_012_after_close_the_title_says_no_database_is_open() {
    let folder = folder();
    let database = new_database(&folder);
    let mut app = App::load(None);
    app.open_database(&database).unwrap();
    app.close_database();
    assert_eq!(app.window.title("5.8.30"), "AV4 (No Database Open)");
}

#[test]
fn avf_012_the_title_follows_next_and_previous_campaign() {
    let folder = folder();
    let database = new_database(&folder);
    let mut app = App::load(None);
    app.open_database(&database).unwrap();
    assert_eq!(
        app.window.title("5.8.30"),
        "AV4  (Campaign 1 For 2007) - Version 5.8.30 Evaluation"
    );
    app.step_campaign(true).unwrap();
    app.step_campaign(true).unwrap();
    assert_eq!(
        app.window.title("5.8.30"),
        "AV4  (Campaign 3 For 2007) - Version 5.8.30 Evaluation"
    );
    app.step_campaign(false).unwrap();
    app.step_campaign(false).unwrap();
    app.step_campaign(false).unwrap();
    assert_eq!(
        app.window.title("5.8.30"),
        "AV4  (Campaign 1 For 2007) - Version 5.8.30 Evaluation",
        "Previous stops at campaign 1"
    );
    // The step is saved in the database, not only shown.
    app.close_database();
    app.open_database(&database).unwrap();
    assert_eq!(
        app.window.title("5.8.30"),
        "AV4  (Campaign 1 For 2007) - Version 5.8.30 Evaluation"
    );
}

#[test]
fn avf_107_the_strip_shows_the_date_the_time_and_the_open_database() {
    assert_eq!(
        open_window().clock_lines(morning()),
        [
            "Tuesday, March 6, 2007  -  9:05:07 AM",
            "Current Database File is: ",
            r"C: \ USERS \ PAT \ DOCUMENTS \ MAPLESTREET.AV4DB",
        ]
    );
    assert_eq!(
        MainWindow::default().clock_lines(at(2007, 12, 25, 15, 40, 0)),
        [
            "Tuesday, December 25, 2007  -  3:40:00 PM",
            "No Database is open."
        ]
    );
    assert_eq!(
        MainWindow::default().clock_lines(at(2008, 1, 1, 0, 0, 9))[0],
        "Tuesday, January 1, 2008  -  12:00:09 AM"
    );
    let page = words(&drawn(open_window(), None));
    assert!(
        page.contains(
            r"Tuesday, March 6, 2007  -  9:05:07 AM|Current Database File is: |C: \ USERS \ PAT \ DOCUMENTS \ MAPLESTREET.AV4DB|"
        ),
        "{page}"
    );
}

#[test]
fn avf_107_the_status_bar_says_what_happened_to_the_database() {
    let folder = folder();
    let path = common::file(&folder, "Elm.AV4DB");
    let name = path.display().to_string().to_uppercase();
    let mut app = App::load(None);

    app.new_database(&path, morning()).unwrap();
    // "sucessfully" is how the original spelled it.
    assert_eq!(
        app.window.status,
        format!("{name} has been created sucessfully.")
    );

    app.close_database();
    assert_eq!(app.window.status, format!("{name} has been closed."));

    app.open_database(&path).unwrap();
    assert_eq!(
        app.window.status,
        format!("{name} has been opened sucessfully.")
    );
    assert!(drawn(app.window.clone(), None).contains("has been opened sucessfully."));
}

#[test]
fn avf_107_registered_to_shows_only_a_registered_name() {
    let mut window = MainWindow::default();
    assert_eq!(window.registered_to(), "");
    assert!(!window.shows_your_name());
    assert!(!drawn(window.clone(), None).contains("Your Name"));

    window.registered = true;
    "Pat Example".clone_into(&mut window.registered_name);
    assert_eq!(window.registered_to(), "Registered To: Pat Example");
    assert!(window.shows_your_name());
    let page = drawn(window, None);
    assert!(page.contains("Registered To: Pat Example"));
    assert!(page.contains("== Your Name ?"), "{page}");
}

#[test]
fn avf_012_the_rust_program_calls_itself_version_6() {
    let window = open_window();
    assert_eq!(av4_desktop::VERSION, "6.0.0");
    assert_eq!(
        window.title(av4_desktop::VERSION),
        "AV4  (Campaign 5 For 2007) - Version 6.0.0 Evaluation"
    );
    assert_eq!(av4_desktop::MATCHES, "5.12.8");
}
