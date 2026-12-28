//! Every look in Blue Eel is a class in `public/assets/app.css` or another
//! sheet, never a `style=""` attribute: its Content Security Policy refuses
//! them (`style-src-attr 'none'`, SPK-T15), so one would draw nothing.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Names that start as the parts do but aren't parts: `Icon`'s wrapper,
/// which has no look, and the practice canvas's id.
const NOT_PARTS: [&str; 2] = ["eel-icon", "eel-canvas"];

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

/// Every source file's path and text.
fn sources() -> Vec<(PathBuf, String)> {
    rust_files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"))
        .into_iter()
        .map(|path| {
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            (path, text)
        })
        .collect()
}

#[test]
fn no_screen_sets_a_style_attribute() {
    let sources = sources();
    assert!(sources.len() > 100, "found only {} files", sources.len());
    for (path, source) in sources {
        assert!(
            !source.contains(" style:"),
            "{} sets a style attribute: use a class in public/assets/app.css",
            path.display()
        );
    }
}

#[test]
fn every_part_has_its_rule_and_every_rule_its_part() {
    let defined = eel_names(&read("public/assets/app.css"), &['.']);
    let mut used = BTreeSet::new();
    for (path, source) in sources() {
        for name in eel_names(&source, &['"', ' ']) {
            assert!(
                defined.contains(&name) || NOT_PARTS.contains(&name.as_str()),
                "{}: app.css has no .{name}",
                path.display()
            );
            used.insert(name);
        }
    }
    for name in defined {
        assert!(used.contains(&name), "nothing uses app.css's .{name}");
    }
}

#[test]
fn every_size_a_picture_is_drawn_at_has_its_class() {
    let css = read("public/assets/app.css");
    // What `Picture` draws when no size is given.
    let mut sizes = BTreeSet::from(["32".to_owned()]);
    for (_, source) in sources() {
        for part in source.split("Picture {").skip(1) {
            let props = part.split('}').next().unwrap_or_default();
            if let Some((_, size)) = props.split_once(" size: ") {
                sizes.insert(size.chars().take_while(char::is_ascii_digit).collect());
            }
        }
    }
    assert!(sizes.len() > 3, "found only {sizes:?}");
    for size in sizes {
        let rule = format!(".learner-picture-{size} {{ width: {size}px; height: {size}px; }}");
        assert!(css.contains(&rule), "app.css has no {rule}");
    }
}
