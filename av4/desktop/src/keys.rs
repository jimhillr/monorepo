//! The Alt-key letters: which menu or control a letter reaches.
//!
//! In the original a letter that only one control had pressed that
//! control. A letter that several had (C is Customers and Compact DB on
//! Exit; P is Products and Previous Campaign) moved to the next of them
//! without pressing it. A menu's letter always opened the menu.

use crate::layout::{self, BackupChoice, SCREEN_BUTTONS, Screen};
use crate::menus::{Command, Context, Line, MENUS};
use crate::window::MainWindow;

/// Something on the main window a key can reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Control {
    /// Next Campaign.
    NextCampaign,
    /// Previous Campaign.
    PreviousCampaign,
    /// One of the ten large buttons.
    Screen(Screen),
    /// One of the three choices in "Backup Options".
    Backup(BackupChoice),
    /// The "Compact DB on Exit" tick box.
    CompactOnExit,
}

/// What an Alt-key letter does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AltKey {
    /// Opens the menu at this place on the menu bar.
    Menu(usize),
    /// Presses the control.
    Press(Control),
    /// Moves to the control without pressing it.
    Focus(Control),
    /// Nothing has that letter.
    Nothing,
}

/// The controls in tab order, each with its caption.
#[must_use]
pub fn controls() -> Vec<(Control, &'static str)> {
    let mut all = vec![
        (Control::NextCampaign, layout::NEXT_CAMPAIGN_CAPTION),
        (Control::PreviousCampaign, layout::PREVIOUS_CAMPAIGN_CAPTION),
    ];
    all.extend(
        SCREEN_BUTTONS
            .iter()
            .map(|button| (Control::Screen(button.screen), button.caption)),
    );
    all.push((Control::CompactOnExit, layout::COMPACT_ON_EXIT_CAPTION));
    all.extend(
        layout::BACKUP_OPTION_LIST
            .iter()
            .map(|option| (Control::Backup(option.choice), option.caption)),
    );
    all
}

/// Whether a control can be used now.
#[must_use]
pub fn enabled(control: Control, window: &MainWindow) -> bool {
    match control {
        Control::NextCampaign | Control::PreviousCampaign => window.campaign_buttons_enabled(),
        Control::Screen(screen) => window.screen_enabled(screen),
        Control::Backup(_) | Control::CompactOnExit => true,
    }
}

/// What Alt and a letter do on the main window, given which control the
/// keyboard is on now.
#[must_use]
pub fn alt_key(letter: char, window: &MainWindow, focused: Option<Control>) -> AltKey {
    let letter = letter.to_ascii_lowercase();
    if let Some(menu) = MENUS
        .iter()
        .position(|menu| layout::access_key(menu.caption) == Some(letter))
    {
        return AltKey::Menu(menu);
    }
    let matches: Vec<Control> = controls()
        .into_iter()
        .filter(|(control, caption)| {
            layout::access_key(caption) == Some(letter) && enabled(*control, window)
        })
        .map(|(control, _)| control)
        .collect();
    match matches.as_slice() {
        [] => AltKey::Nothing,
        [only] => AltKey::Press(*only),
        several => {
            let next = focused
                .and_then(|now| several.iter().position(|c| *c == now))
                .map_or(0, |at| (at + 1) % several.len());
            AltKey::Focus(several[next])
        }
    }
}

/// What a letter chooses in an open menu: the entry with that letter, if
/// it can be chosen and no other entry shares the letter.
#[must_use]
pub fn menu_key(letter: char, menu: usize, context: &Context) -> Option<Command> {
    let letter = letter.to_ascii_lowercase();
    let lines = MENUS.get(menu)?.lines(context);
    let mut matches = lines.iter().filter_map(|line| match line {
        Line::Entry {
            caption,
            command,
            enabled: true,
            ..
        } if entry_key(caption, *command) == Some(letter) => Some(*command),
        _ => None,
    });
    let first = matches.next()?;
    matches.next().is_none().then_some(first)
}

/// An entry's letter. A database on the last-used list is reached by its
/// number, and an `&` in its path is only part of the path.
#[must_use]
pub fn entry_key(caption: &str, command: Command) -> Option<char> {
    match command {
        Command::OpenRecent(number) if number < 10 => char::from_digit(u32::from(number), 10),
        Command::OpenRecent(_) => None,
        _ => layout::access_key(caption),
    }
}
