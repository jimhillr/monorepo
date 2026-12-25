//! Shared by the test files: made-up databases in a throwaway folder, a
//! fixed moment, and the main window drawn to text.
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use av4_core::campaign::Campaign;
use av4_desktop::ui::MainWindowView;
use av4_desktop::window::{MainWindow, OpenDatabase};
use chrono::{NaiveDate, NaiveDateTime};
use dioxus::prelude::*;
use tempfile::TempDir;

/// 9:05:07 in the morning of Tuesday, March 6, 2007.
pub fn morning() -> NaiveDateTime {
    at(2007, 3, 6, 9, 5, 7)
}

/// A moment.
pub fn at(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(year, month, day)
        .unwrap()
        .and_hms_opt(hour, minute, second)
        .unwrap()
}

/// A throwaway folder that is deleted when the test ends.
pub fn folder() -> TempDir {
    tempfile::tempdir().unwrap()
}

/// The path of a file in a folder.
pub fn file(folder: &TempDir, name: &str) -> PathBuf {
    folder.path().join(name)
}

/// The name of a made-up representative's database.
pub const DATABASE: &str = "MapleStreet.AV4DB";

/// A new, empty database for 2007 in the folder, closed again.
pub fn new_database(folder: &TempDir) -> PathBuf {
    let path = file(folder, DATABASE);
    drop(av4_desktop::files::create(&path, 2007).unwrap());
    path
}

/// Adds a made-up customer, so a copy can be told from an empty file.
pub fn add_customer(path: &Path, last_name: &str) {
    let db = rusqlite::Connection::open(path).unwrap();
    db.execute(
        "INSERT INTO customers (number, last_name) VALUES ((SELECT COUNT(*) + 1 FROM customers), ?1)",
        [last_name],
    )
    .unwrap();
}

/// The last names of the customers in a database file.
pub fn customers(path: &Path) -> Vec<String> {
    let db = rusqlite::Connection::open(path).unwrap();
    let mut names = db
        .prepare("SELECT last_name FROM customers ORDER BY number")
        .unwrap();
    names
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

/// A main window with a made-up database open in campaign 5 of 2007.
pub fn open_window() -> MainWindow {
    MainWindow {
        database: Some(OpenDatabase {
            path: r"C:\Users\Pat\Documents\MapleStreet.AV4DB".to_owned(),
            campaign: Campaign {
                year: 2007,
                number: 5,
            },
        }),
        ..MainWindow::default()
    }
}

/// The main window as the text of its page, with one menu open or none.
pub fn drawn(window: MainWindow, open_menu: Option<usize>) -> String {
    let mut page = VirtualDom::new_with_props(Page, PageProps { window, open_menu });
    page.rebuild_in_place();
    dioxus_ssr::render(&page)
}

#[component]
fn Page(window: MainWindow, open_menu: Option<usize>) -> Element {
    let clock = window.clock_lines(morning());
    rsx! {
        MainWindowView { window, clock, open_menu }
    }
}

/// The words of the page in the order they are drawn, tags dropped and a
/// bar between one control's words and the next. The underline round an
/// Alt-key letter does not split a word.
pub fn words(page: &str) -> String {
    let page = page.replace("<u>", "").replace("</u>", "");
    let mut words = String::new();
    let mut rest = page.as_str();
    while let Some(start) = rest.find('<') {
        words.push_str(&rest[..start]);
        let tag = &rest[start..];
        let end = tag.find('>').map_or(tag.len(), |end| end + 1);
        // A comment only marks where a piece of text starts.
        if !tag.starts_with("<!--") {
            words.push('|');
        }
        rest = &tag[end..];
    }
    words.push_str(rest);
    words
        .split('|')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("|")
}
