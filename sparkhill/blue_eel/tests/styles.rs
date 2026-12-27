//! Blue Eel's parts are classes in `public/assets/app.css`, not `style=""`
//! attributes, so its Content Security Policy can stop allowing them
//! (SPK-T15, `../issues/blue-eel-csp-without-style-attributes.md`).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The screens already moved to classes. A file whose last
/// `style:` goes joins the list.
const MOVED: [&str; 40] = [
    "components/actor_chip.rs",
    "components/class_pictures.rs",
    "components/forget_learner.rs",
    "components/grants.rs",
    "components/grown_ups.rs",
    "components/learner_data.rs",
    "components/my_class.rs",
    "components/my_class/program_form.rs",
    "components/my_learners.rs",
    "components/save_copy.rs",
    "components/schools.rs",
    "components/schools/adding.rs",
    "components/schools/class_card.rs",
    "components/schools/class_practice.rs",
    "components/schools/home_list.rs",
    "components/schools/school_card.rs",
    "components/set_up_family.rs",
    "components/setup_prompt.rs",
    "components/share_panel.rs",
    "components/sign_in_here.rs",
    "experts/learners/held.rs",
    "pages/congratulations.rs",
    "pages/data.rs",
    "pages/grown_ups.rs",
    "pages/help.rs",
    "pages/home.rs",
    "pages/join.rs",
    "pages/join/grants.rs",
    "pages/money.rs",
    "pages/my_class.rs",
    "pages/my_learners.rs",
    "pages/not_found.rs",
    "pages/personas.rs",
    "pages/practice_settings.rs",
    "pages/sharing.rs",
    "pages/sign_in.rs",
    "pages/start_session.rs",
    "pages/welcome.rs",
    "pages/your_account.rs",
    "parts.rs",
];

fn read(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Every `.rs` file under `dir`.
fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    entries
        .flatten()
        .flat_map(|entry| {
            let path = entry.path();
            if path.is_dir() {
                rust_files(&path)
            } else if path.extension().is_some_and(|e| e == "rs") {
                vec![path]
            } else {
                Vec::new()
            }
        })
        .collect()
}

/// The words in `text` that start with `start` and `eel-`, without `start`.
/// Class names hold only small letters, digits and hyphens.
fn eel_names(text: &str, starts: &[char]) -> BTreeSet<String> {
    text.match_indices("eel-")
        .filter(|(at, _)| text[..*at].ends_with(starts))
        .map(|(at, _)| {
            text[at..]
                .chars()
                .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-')
                .collect()
        })
        .collect()
}

#[test]
fn the_moved_screens_set_no_style_attribute() {
    for file in MOVED {
        let source = read(&format!("src/{file}"));
        assert!(
            !source.contains(" style:"),
            "src/{file} sets a style attribute: use a class in public/assets/app.css"
        );
    }
}

#[test]
fn every_part_a_moved_screen_names_has_its_rule() {
    let css = read("public/assets/app.css");
    let defined = eel_names(&css, &['.']);
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for file in MOVED {
        let source = read(&format!("src/{file}"));
        for name in eel_names(&source, &['"', ' ']) {
            assert!(
                defined.contains(&name),
                "src/{file}: app.css has no .{name}"
            );
        }
    }
    // And no rule is left behind when the last screen stops using it.
    let all: String = rust_files(&src)
        .iter()
        .map(|path| std::fs::read_to_string(path).unwrap_or_default())
        .collect();
    let used = eel_names(&all, &['"', ' ']);
    for name in defined {
        assert!(used.contains(&name), "nothing uses app.css's .{name}");
    }
}
