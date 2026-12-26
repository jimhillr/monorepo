//! The choices a driver makes that need no window to make: how a
//! caption is matched, which button answers a message box, which menu
//! entry a path means. Kept apart from the Windows code so they are
//! tested everywhere.

use crate::plan::Answer;

/// A caption with its `&` marks taken out, in lower case, for matching.
#[must_use]
pub fn plain(caption: &str) -> String {
    caption.replace('&', "").trim().to_lowercase()
}

/// Which of a message box's buttons to press, by position in
/// `captions`. A file window is always backed out of. Otherwise the
/// planned answer picks Yes or OK, or No or Cancel; a box with neither
/// (only OK when the plan refuses, say) gets what it has.
#[must_use]
pub fn button(captions: &[String], is_file_window: bool, answer: Answer) -> Option<usize> {
    let wanted: &[&str] = match (is_file_window, answer) {
        (true, _) => &["cancel"],
        (false, Answer::Agree) => &["yes", "ok", "no", "cancel"],
        (false, Answer::Refuse) => &["no", "cancel", "ok", "yes"],
    };
    wanted
        .iter()
        .find_map(|want| captions.iter().position(|caption| plain(caption) == *want))
        .or(if captions.is_empty() { None } else { Some(0) })
}

/// Whether a menu entry's captions, from the menu bar down, are the
/// path a plan names (`&File > &Backup Database`).
#[must_use]
pub fn is_menu_path(entry: &[String], path: &str) -> bool {
    entry
        .iter()
        .map(|part| plain(part))
        .eq(path.split(" > ").map(plain))
}

/// The key that, with Alt, presses a caption's underlined letter.
#[must_use]
pub fn alt_key(caption: &str) -> Option<u16> {
    let (_, rest) = caption.split_once('&')?;
    let letter = rest.chars().next().filter(char::is_ascii_alphanumeric)?;
    u8::try_from(letter.to_ascii_uppercase())
        .ok()
        .map(u16::from)
}

#[cfg(test)]
mod tests {
    use super::{alt_key, button, is_menu_path, plain};
    use crate::plan::Answer;

    fn captions(list: &[&str]) -> Vec<String> {
        list.iter().map(|&caption| caption.to_owned()).collect()
    }

    #[test]
    fn captions_match_whatever_their_marks_and_case() {
        assert_eq!(plain("E&xit"), plain("exit"));
        assert_eq!(plain(" &Next Campaign "), "next campaign");
    }

    #[test]
    fn a_yes_no_box_gets_the_planned_answer() {
        let box_buttons = captions(&["&Yes", "&No"]);
        assert_eq!(button(&box_buttons, false, Answer::Agree), Some(0));
        assert_eq!(button(&box_buttons, false, Answer::Refuse), Some(1));
    }

    #[test]
    fn a_box_with_only_ok_gets_ok_either_way() {
        let box_buttons = captions(&["OK"]);
        assert_eq!(button(&box_buttons, false, Answer::Agree), Some(0));
        assert_eq!(button(&box_buttons, false, Answer::Refuse), Some(0));
    }

    #[test]
    fn a_file_window_is_always_backed_out_of() {
        let window = captions(&["&Open", "Cancel"]);
        assert_eq!(button(&window, true, Answer::Agree), Some(1));
        assert_eq!(button(&window, true, Answer::Refuse), Some(1));
    }

    #[test]
    fn a_box_with_unknown_buttons_gets_its_first_and_one_with_none_gets_none() {
        assert_eq!(
            button(&captions(&["Continue", "Quit"]), false, Answer::Refuse),
            Some(0)
        );
        assert_eq!(button(&[], false, Answer::Agree), None);
    }

    #[test]
    fn a_menu_path_matches_entry_by_entry() {
        let entry = captions(&["&File", "&Backup Database"]);
        assert!(is_menu_path(&entry, "&File > &Backup Database"));
        assert!(is_menu_path(&entry, "File > Backup Database"));
        assert!(!is_menu_path(&entry, "&File > &Restore Backup"));
        assert!(!is_menu_path(&entry, "&File"));
    }

    #[test]
    fn a_tab_answers_to_alt_and_its_underlined_letter() {
        assert_eq!(alt_key("&1. Payments"), Some(u16::from(b'1')));
        assert_eq!(alt_key("Ta&xes"), Some(u16::from(b'X')));
        assert_eq!(alt_key("General"), None);
    }
}
