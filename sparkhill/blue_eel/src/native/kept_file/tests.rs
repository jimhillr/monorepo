//! The file the native app keeps things in: the calls it answers, and what
//! a crash, a second window or a broken disk leaves behind.

use super::*;
use crate::kept::tests::cases;
use serde_json::json;

/// A folder of one test's own, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new(test: &str) -> Folder {
        let folder = std::env::temp_dir().join(format!("blue-eel-{test}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        Folder(folder)
    }

    fn kept(&self) -> Kept {
        Kept(Some(self.0.clone()))
    }

    fn holds(&self) -> Keys {
        read(&self.0).expect("the file")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn get(kept: &Kept, key: &str) -> String {
    let answer = kept.answer("store.get", &[json!("local"), json!(key)]);
    answer
        .and_then(|a| a.as_str().map(str::to_owned))
        .expect("an answer")
}

fn set(kept: &Kept, key: &str, value: &str) {
    let answer = kept.answer("store.write", &[json!("local"), json!([[key, value]])]);
    assert_eq!(answer, Some(json!("ok")));
}

/// The file does what the store in memory does (`../../kept/tests.rs`).
#[test]
fn every_case_holds_for_the_file() {
    for case in cases() {
        let folder = Folder::new("cases");
        fs::create_dir_all(&folder.0).expect("a folder");
        write(&folder.0, &case.before()).expect("a file");
        let answer = folder.kept().answer(case.name(), case.args());
        let answer = answer.unwrap_or_else(|| panic!("{}: not answered", case.about));
        case.check(&answer, &folder.holds())
            .unwrap_or_else(|e| panic!("{e}"));
    }
}

#[test]
fn the_windows_own_calls_leave_the_file_alone() {
    let folder = Folder::new("session");
    let args = [json!("session"), json!("k")];
    assert_eq!(folder.kept().answer("store.get", &args), None);
    assert_eq!(folder.kept().before("canvas.clear", &[]), None);
    assert!(!folder.0.exists(), "nothing was kept");
}

/// The battery can run out at any moment of a save.
#[test]
fn a_save_cut_short_leaves_what_was_kept_before() {
    let folder = Folder::new("cut-short");
    set(&folder.kept(), "blueeel.place.Ada", "word");
    for half in ["", "{\"blueeel.place.Ada\":\"cap"] {
        fs::write(folder.0.join(NEW_FILE), half).expect("half a file");
        assert_eq!(get(&folder.kept(), "blueeel.place.Ada"), "word");
    }
    set(&folder.kept(), "blueeel.place.Ada", "capital");
    assert_eq!(get(&folder.kept(), "blueeel.place.Ada"), "capital");
    assert!(
        !folder.0.join(NEW_FILE).exists(),
        "the new file took the old one's place"
    );
}

#[test]
fn windows_open_at_once_keep_each_others_saves() {
    let folder = Folder::new("windows");
    std::thread::scope(|scope| {
        for window in 0..4 {
            let kept = folder.kept();
            scope.spawn(move || {
                for i in 0..10 {
                    set(&kept, &format!("blueeel.place.{window}-{i}"), "letter");
                }
            });
        }
    });
    assert_eq!(folder.holds().len(), 40);
}

#[test]
fn a_file_that_cant_be_read_is_never_written_over() {
    let folder = Folder::new("unreadable");
    // Reading a folder fails for everyone, an administrator included.
    fs::create_dir_all(folder.0.join(FILE)).expect("a folder in the file's place");
    set(&folder.kept(), "blueeel.learner", "Ada");
    assert_eq!(get(&folder.kept(), "blueeel.learner"), "");
    assert!(folder.0.join(FILE).is_dir());
}

#[test]
fn a_damaged_file_starts_afresh() {
    let folder = Folder::new("damaged");
    set(&folder.kept(), "blueeel.learner", "Ada");
    fs::write(folder.0.join(FILE), "\0\0\0").expect("damage");
    assert_eq!(get(&folder.kept(), "blueeel.learner"), "");
    set(&folder.kept(), "blueeel.learner", "Bo");
    assert_eq!(get(&folder.kept(), "blueeel.learner"), "Bo");
}

#[test]
fn with_nowhere_to_keep_things_the_app_still_works() {
    let kept = Kept(None);
    set(&kept, "blueeel.learner", "Ada");
    assert_eq!(get(&kept, "blueeel.learner"), "");
}

#[cfg(unix)]
#[test]
fn only_the_person_signed_in_can_read_it() {
    use std::os::unix::fs::PermissionsExt;
    let folder = Folder::new("private");
    set(&folder.kept(), "blueeel.learner", "Ada");
    let mode = |path: &Path| fs::metadata(path).expect("there").permissions().mode() & 0o777;
    assert_eq!(mode(&folder.0), 0o700);
    assert_eq!(mode(&folder.0.join(FILE)), 0o600);
}
