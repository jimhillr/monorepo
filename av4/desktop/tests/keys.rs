//! The Alt-key letters of the main window, checked against the `&` in
//! each caption of the original form.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_desktop::keys::{self, AltKey, Control};
use av4_desktop::layout::{self, SCREEN_BUTTONS, Screen};
use av4_desktop::menus::{Command, Context, MENUS};
use av4_desktop::window::MainWindow;
use common::{drawn, open_window};

#[test]
fn avf_103_every_button_keeps_its_alt_key_letter() {
    let letters: Vec<_> = SCREEN_BUTTONS
        .iter()
        .map(|button| {
            (
                layout::plain(button.caption),
                layout::access_key(button.caption).unwrap(),
            )
        })
        .collect();
    assert_eq!(
        letters,
        [
            ("Customers".to_owned(), 'c'),
            ("Products".to_owned(), 'p'),
            ("Options".to_owned(), 'o'),
            ("Inventory".to_owned(), 'i'),
            ("Reports".to_owned(), 'r'),
            ("Expenses".to_owned(), 'e'),
            ("Utilities".to_owned(), 'u'),
            ("Histories".to_owned(), 'h'),
            ("Web Submission".to_owned(), 'w'),
            ("Exit".to_owned(), 'x'),
        ]
    );
    assert_eq!(layout::access_key(layout::NEXT_CAMPAIGN_CAPTION), Some('n'));
    assert_eq!(
        layout::access_key(layout::PREVIOUS_CAMPAIGN_CAPTION),
        Some('p')
    );
    assert_eq!(
        layout::access_key(layout::COMPACT_ON_EXIT_CAPTION),
        Some('c')
    );
    let menus: Vec<_> = MENUS
        .iter()
        .map(|menu| layout::access_key(menu.caption).unwrap())
        .collect();
    assert_eq!(menus, ['f', 'm', 'h', 'r']);
}

#[test]
fn avf_103_the_letter_is_underlined_on_the_window() {
    let page = drawn(open_window(), None);
    for caption in [
        "<u>C</u>ustomers",
        "E<u>x</u>it",
        "<u>N</u>ext Campaign",
        "<u>W</u>eb Submission",
        "<u>C</u>ompact DB on Exit",
        "<u>F</u>ile",
    ] {
        assert!(page.contains(caption), "{caption} missing");
    }
}

#[test]
fn avf_103_a_letter_one_control_has_presses_it() {
    let window = open_window();
    assert_eq!(
        keys::alt_key('x', &window, None),
        AltKey::Press(Control::Screen(Screen::Exit))
    );
    assert_eq!(
        keys::alt_key('O', &window, None),
        AltKey::Press(Control::Screen(Screen::Options))
    );
    assert_eq!(
        keys::alt_key('n', &window, None),
        AltKey::Press(Control::NextCampaign)
    );
    assert_eq!(
        keys::alt_key('i', &window, None),
        AltKey::Press(Control::Screen(Screen::Inventory))
    );
    assert_eq!(
        keys::alt_key('w', &window, None),
        AltKey::Press(Control::Screen(Screen::WebSubmission))
    );
    assert_eq!(keys::alt_key('z', &window, None), AltKey::Nothing);
}

#[test]
fn avf_103_a_letter_several_controls_share_moves_between_them() {
    let window = open_window();
    let customers = Control::Screen(Screen::Customers);
    assert_eq!(keys::alt_key('c', &window, None), AltKey::Focus(customers));
    assert_eq!(
        keys::alt_key('c', &window, Some(customers)),
        AltKey::Focus(Control::CompactOnExit)
    );
    assert_eq!(
        keys::alt_key('c', &window, Some(Control::CompactOnExit)),
        AltKey::Focus(customers)
    );
    assert_eq!(
        keys::alt_key('p', &window, None),
        AltKey::Focus(Control::PreviousCampaign)
    );
}

#[test]
fn avf_103_a_menus_letter_opens_the_menu() {
    let window = open_window();
    assert_eq!(keys::alt_key('f', &window, None), AltKey::Menu(0));
    assert_eq!(keys::alt_key('m', &window, None), AltKey::Menu(1));
    // Help and Register have the letters of Histories and Reports; the
    // menu bar comes first.
    assert_eq!(keys::alt_key('h', &window, None), AltKey::Menu(2));
    assert_eq!(keys::alt_key('r', &window, None), AltKey::Menu(3));
}

#[test]
fn avf_103_grayed_out_controls_do_not_answer_their_letters() {
    let closed = MainWindow::default();
    assert_eq!(keys::alt_key('o', &closed, None), AltKey::Nothing);
    assert_eq!(keys::alt_key('n', &closed, None), AltKey::Nothing);
    // With Customers grayed out, C is only the Compact tick box.
    assert_eq!(
        keys::alt_key('c', &closed, None),
        AltKey::Press(Control::CompactOnExit)
    );
    assert_eq!(
        keys::alt_key('x', &closed, None),
        AltKey::Press(Control::Screen(Screen::Exit))
    );
}

#[test]
fn avf_103_a_letter_chooses_from_an_open_menu() {
    let closed = Context::default();
    let open = Context {
        database_open: true,
        recent: vec!["Oak.AV4DB".to_owned()],
        ..Context::default()
    };
    assert_eq!(keys::menu_key('n', 0, &closed), Some(Command::NewDatabase));
    assert_eq!(keys::menu_key('N', 0, &open), None, "New is grayed out");
    assert_eq!(keys::menu_key('x', 0, &open), Some(Command::Exit));
    assert_eq!(keys::menu_key('b', 0, &open), Some(Command::BackupDatabase));
    assert_eq!(keys::menu_key('a', 2, &open), Some(Command::About));
    // Restore and Repair share R, so R alone chooses neither.
    assert_eq!(keys::menu_key('r', 0, &closed), None);
    // A database on the last-used list is chosen by its number.
    let listed = Context {
        recent: vec!["Oak.AV4DB".to_owned(), "Elm.AV4DB".to_owned()],
        ..Context::default()
    };
    assert_eq!(
        keys::menu_key('2', 0, &listed),
        Some(Command::OpenRecent(2))
    );
}

#[test]
fn avf_103_tab_moves_through_the_buttons_in_the_originals_order() {
    let order: Vec<_> = SCREEN_BUTTONS
        .iter()
        .map(|button| button.tab_index)
        .collect();
    assert_eq!(order, [4, 5, 6, 7, 8, 9, 10, 11, 12, 13]);
    assert_eq!(layout::tab::COMPACT_ON_EXIT, 14);
    let choices: Vec<_> = layout::BACKUP_OPTION_LIST
        .iter()
        .map(|option| option.tab_index)
        .collect();
    assert_eq!(choices, [16, 17, 18]);
    let page = drawn(open_window(), None);
    for index in (4..=14).chain(16..=18) {
        assert!(
            page.contains(&format!("tabindex=\"{index}\"")),
            "tab stop {index}"
        );
    }
}
