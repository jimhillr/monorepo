//! Holds each letter set's lettering version to its files: the newest
//! change in a set's `lettering.json` records the hash of the set's letter
//! files, so a test fails when a letter file changes without a new version.
//!
//! To change a letter: edit its file (or, for the rigid set, the traced
//! file or `rigid-letters/shapes.txt`, then regenerate it), add a change at
//! the end of the set's `lettering.json` with the next version, the date,
//! what changed and `"files": ""`, and run
//! `UPDATE_LETTERING=1 cargo test lettering` in `tracing` to fill in the
//! hash.

use super::fit::file_stem;
use super::set::{LetterSet, Lettering};
use super::{files, folder};

/// The hash of `set`'s letter files: FNV-1a, 64 bits, over each file's
/// name and text in order. It only has to notice a change.
pub fn hash(set: LetterSet) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for (c, text) in files::files(set) {
        for byte in file_stem(*c).bytes().chain(*b"\n").chain(text.bytes()) {
            h ^= u64::from(byte);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    format!("fnv1a64:{h:016x}")
}

/// `major.minor` as numbers.
fn number(version: &str) -> Option<(u32, u32)> {
    let (major, minor) = version.split_once('.')?;
    Some((major.parse().ok()?, minor.parse().ok()?))
}

fn path(set: LetterSet) -> String {
    format!("{}/lettering.json", folder(set))
}

fn lettering(set: LetterSet) -> Lettering {
    set.lettering()
        .cloned()
        .unwrap_or_else(|| panic!("{} doesn't read", path(set)))
}

#[test]
fn every_change_to_the_letters_has_a_new_lettering_version() {
    for set in LetterSet::ALL {
        let fresh = hash(set);
        let Some(last) = lettering(set).changes.last().cloned() else {
            panic!("{}: no changes", path(set));
        };
        if last.files.is_empty() && std::env::var_os("UPDATE_LETTERING").is_some() {
            let file = path(set);
            let text = std::fs::read_to_string(&file).unwrap_or_default();
            let filled = text.replacen("\"files\": \"\"", &format!("\"files\": \"{fresh}\""), 1);
            if let Err(e) = std::fs::write(&file, filled) {
                panic!("can't write {file}: {e}");
            }
            continue;
        }
        assert!(
            last.files == fresh,
            "{}: the {} letter files changed since version {}. Add a change \
             with the next version and \"files\": \"\", then run \
             UPDATE_LETTERING=1 cargo test lettering",
            path(set),
            set.as_str(),
            last.version,
        );
    }
}

#[test]
fn lettering_versions_go_up_and_each_has_its_own_files() {
    for set in LetterSet::ALL {
        let changes = lettering(set).changes;
        for c in &changes {
            assert!(number(&c.version).is_some(), "{}: {}", path(set), c.version);
            assert!(!c.what.trim().is_empty(), "{}: {}", path(set), c.version);
            assert_eq!(c.date.len(), 10, "{}: {}", path(set), c.date);
        }
        for pair in changes.windows(2) {
            assert!(
                number(&pair[0].version) < number(&pair[1].version),
                "{}: {} then {}",
                path(set),
                pair[0].version,
                pair[1].version
            );
            assert_ne!(pair[0].files, pair[1].files, "{}", path(set));
        }
    }
}

#[test]
fn the_sets_have_different_files() {
    assert_ne!(hash(LetterSet::Traced), hash(LetterSet::Rigid));
}
