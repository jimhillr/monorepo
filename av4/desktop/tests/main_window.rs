//! The main window: its buttons, its menus and where they sit, checked
//! against the original's own form as release 5.12.8 carries it
//! (docs/legacy/main-window.md).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_desktop::layout::{self, SCREEN_BUTTONS, Screen};
use av4_desktop::menus::{Command, Context, FILE, HELP, Line, MENUS, MISC};
use av4_desktop::window::MainWindow;
use common::{drawn, open_window, words};

fn captions(lines: &[Line]) -> Vec<String> {
    lines
        .iter()
        .map(|line| match line {
            Line::Entry { caption, .. } => caption.clone(),
            Line::Separator => "-".to_owned(),
        })
        .collect()
}

#[test]
fn avf_100_the_main_window_has_the_originals_buttons_and_menus() {
    let page = words(&drawn(open_window(), None));
    // The menu bar, then the form top to bottom, left to right.
    for expected in [
        "File|Misc|Help|Register |",
        "Main Menu|Next Campaign|Previous Campaign|",
        "Customers|Products|Options|Inventory|Reports|Expenses|Utilities|Histories|Web Submission|Exit|",
        "SierraSoft Ltd |Product Databases|Compact DB on Exit|Backup Options|Auto|Manual|None",
    ] {
        assert!(page.contains(expected), "{expected} missing from {page}");
    }

    let open = Context {
        database_open: true,
        ..Context::default()
    };
    assert_eq!(
        captions(&FILE.lines(&open)),
        [
            "&New Database",
            "&Open Existing Database",
            "&Close Database",
            "&Backup Database",
            "&Restore Backup",
            "&Repair Database",
            "&Compact Database",
            "-",
            "E&xit",
            "-",
            "&Import Product Database",
        ]
    );
    assert_eq!(
        captions(&MISC.lines(&open)),
        [
            "&Print Screen",
            // "Positon" is how the original spells it on this window.
            "&Reset Screen Size / Positon",
            "-",
            "&Reset All Screens Sizes / Positions",
            "&Reset All Grids",
        ]
    );
    assert_eq!(
        captions(&HELP.lines(&open)),
        ["&Help", "&About", "&Order This Software"]
    );
}

#[test]
fn avf_100_an_open_menu_draws_its_entries_under_its_name() {
    let page = words(&drawn(open_window(), Some(0)));
    assert!(
        page.contains(
            "File|New Database|Open Existing Database|Close Database|Backup Database|Restore Backup|Repair Database|Compact Database|Exit|Import Product Database|Misc|"
        ),
        "{page}"
    );
    let help = words(&drawn(open_window(), Some(2)));
    assert!(
        help.contains("Help|Help|F1|About|Order This Software|"),
        "{help}"
    );
}

#[test]
fn avf_100_entries_left_out_of_the_port_are_not_on_the_menus() {
    for menu in MENUS {
        for registered in [false, true] {
            let context = Context {
                registered,
                ..Context::default()
            };
            for line in menu.lines(&context) {
                if let Line::Entry { command, .. } = line {
                    assert!(
                        !matches!(command, Command::Upload | Command::Download),
                        "upload and download went with the servers they used"
                    );
                }
            }
        }
    }
}

#[test]
fn avf_100_a_registered_copy_is_not_offered_the_order_form() {
    let registered = Context {
        registered: true,
        ..Context::default()
    };
    assert_eq!(captions(&HELP.lines(&registered)), ["&Help", "&About"]);
}

#[test]
fn avf_104_every_control_sits_where_the_original_form_put_it() {
    // The form is 10455 by 5205 twips: 697 by 347 pixels.
    assert_eq!(layout::CLIENT.pixels(), (697, 347));
    // Two rows of five buttons, each 125 by 52 pixels, 136 pixels apart.
    let places: Vec<_> = SCREEN_BUTTONS.iter().map(|b| b.rect.pixels()).collect();
    assert_eq!(
        places,
        [
            (8, 120, 125, 52),
            (144, 120, 125, 52),
            (280, 120, 125, 52),
            (416, 120, 125, 52),
            (552, 120, 125, 52),
            (8, 176, 125, 52),
            (144, 176, 125, 52),
            (280, 176, 125, 52),
            (416, 176, 125, 52),
            (552, 176, 125, 52),
        ]
    );
    assert_eq!(layout::HEADING_BOX.pixels(), (8, 8, 521, 41));
    assert_eq!(layout::NEXT_CAMPAIGN.pixels(), (536, 8, 137, 20));
    assert_eq!(layout::PREVIOUS_CAMPAIGN.pixels(), (536, 28, 137, 20));
    assert_eq!(layout::CLOCK.pixels(), (8, 56, 665, 57));
    assert_eq!(layout::COMPANY_LINK.pixels(), (8, 232, 109, 19));
    assert_eq!(layout::PRODUCTS_LINK.pixels(), (8, 256, 146, 19));
    assert_eq!(layout::COMPACT_ON_EXIT.pixels(), (352, 240, 121, 17));
    assert_eq!(layout::BACKUP_OPTIONS.pixels(), (488, 232, 185, 41));
    assert_eq!(layout::REGISTERED_TO.pixels(), (8, 280, 529, 21));
    assert_eq!(layout::YOUR_NAME.pixels(), (544, 280, 129, 21));
    assert_eq!(layout::STATUS_BAR.pixels(), (8, 304, 665, 25));
    // Inside Backup Options: Auto, Manual, None, left to right.
    let choices: Vec<_> = layout::BACKUP_OPTION_LIST
        .iter()
        .map(|option| (option.caption, option.rect.pixels()))
        .collect();
    assert_eq!(
        choices,
        [
            ("Auto", (8, 16, 49, 17)),
            ("Manual", (64, 16, 57, 17)),
            ("None", (128, 16, 49, 17)),
        ]
    );
}

#[test]
fn avf_104_controls_keep_their_share_of_the_window_as_it_grows() {
    // Customers starts 120 twips into a panel 10305 wide and 1800 down
    // one 5025 high, and the drawn button says so.
    let customers = SCREEN_BUTTONS[0];
    assert_eq!(customers.screen, Screen::Customers);
    assert_eq!(
        customers.rect.css(),
        "left:1.164%;top:35.821%;width:18.195%;height:15.522%;"
    );
    let page = drawn(open_window(), None);
    assert!(page.contains(&customers.rect.css()), "{page}");
}

#[test]
fn avf_104_the_strips_keep_the_originals_colors() {
    let page = drawn(open_window(), None);
    for color in ["#0000ff", "#ffffc0", "#ffe0c0"] {
        assert!(page.contains(color), "{color} missing");
    }
}

#[test]
fn avf_104_buttons_carry_the_originals_tips() {
    let page = drawn(open_window(), None);
    for tip in [
        "Search / Update Customers, Process Orders.",
        "Maintain Product Information.",
        "Set Current Campaign / Year, Set Processing Options.",
        "View / Print Reports.",
        "Enter expenses and amounts due on invoice.",
        "Misc. Utility Functions.",
        "Search Order History.",
        "Maintain Inventory.",
        "Order Summary / Web Submission.",
        "Exit Customer Management System, Remember to keep current backups.",
        "Change Current Campaign. See Title Bar For Current Campaign Setting. ",
    ] {
        assert!(page.contains(&format!("title=\"{tip}\"")), "{tip} missing");
    }
}

#[test]
fn avf_105_buttons_wait_for_a_database() {
    let closed = MainWindow::default();
    for button in SCREEN_BUTTONS {
        assert_eq!(
            closed.screen_enabled(button.screen),
            button.screen == Screen::Exit,
            "{:?} with no database",
            button.screen
        );
        assert!(open_window().screen_enabled(button.screen));
    }
    assert!(!closed.campaign_buttons_enabled());
    assert!(open_window().campaign_buttons_enabled());

    // Nine buttons and the two campaign buttons are drawn grayed out.
    assert_eq!(drawn(closed, None).matches("disabled").count(), 11);
    assert_eq!(drawn(open_window(), None).matches("disabled").count(), 0);
}

#[test]
fn avf_105_file_entries_follow_whether_a_database_is_open() {
    let enabled = |open: bool| -> Vec<(Command, bool)> {
        let context = Context {
            database_open: open,
            ..Context::default()
        };
        FILE.lines(&context)
            .into_iter()
            .filter_map(|line| match line {
                Line::Entry {
                    command, enabled, ..
                } => Some((command, enabled)),
                Line::Separator => None,
            })
            .collect()
    };
    assert_eq!(
        enabled(false),
        [
            (Command::NewDatabase, true),
            (Command::OpenDatabase, true),
            (Command::CloseDatabase, false),
            (Command::BackupDatabase, false),
            (Command::RestoreBackup, true),
            (Command::RepairDatabase, true),
            (Command::CompactDatabase, true),
            (Command::Exit, true),
            (Command::ImportProductDatabase, false),
        ]
    );
    assert_eq!(
        enabled(true),
        [
            (Command::NewDatabase, false),
            (Command::OpenDatabase, false),
            (Command::CloseDatabase, true),
            (Command::BackupDatabase, true),
            (Command::RestoreBackup, false),
            (Command::RepairDatabase, false),
            (Command::CompactDatabase, false),
            (Command::Exit, true),
            (Command::ImportProductDatabase, true),
        ]
    );
}

#[test]
fn avf_131_the_main_window_has_the_two_buttons_and_the_backup_choice_of_5_12_8() {
    let tip = |screen: Screen| {
        SCREEN_BUTTONS
            .iter()
            .find(|button| button.screen == screen)
            .map(|button| layout::filled(button.tip))
            .unwrap()
    };
    assert_eq!(SCREEN_BUTTONS.len(), 10);
    assert_eq!(tip(Screen::Inventory).trim(), "Maintain Inventory.");
    assert_eq!(
        tip(Screen::WebSubmission).trim(),
        "Order Summary / Web Submission."
    );

    let page = words(&drawn(open_window(), None));
    assert!(page.contains("Backup Options|Auto|Manual|None"), "{page}");
    assert!(!page.contains("Backup DB on Exit"), "{page}");

    let context = Context {
        database_open: true,
        ..Context::default()
    };
    assert_eq!(
        captions(&MISC.lines(&context)),
        [
            "&Print Screen",
            "&Reset Screen Size / Positon",
            "-",
            "&Reset All Screens Sizes / Positions",
            "&Reset All Grids",
        ]
    );
}
