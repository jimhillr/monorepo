//! Holds each lettering version to its files: a version's `lettering.json`
//! records the hash of its letter files, and a test fails when they change,
//! so feedback that names a version always means the same shapes.
//!
//! To change the letters, don't edit a version: add the next one, as
//! "Adding a lettering version" in `tracing/README.md` says. Its
//! `lettering.json` starts with `"files": ""`; run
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

fn path(set: LetterSet) -> String {
    format!("{}/lettering.json", folder(set))
}

fn lettering(set: LetterSet) -> Lettering {
    set.lettering()
        .cloned()
        .unwrap_or_else(|| panic!("{} doesn't read", path(set)))
}

#[test]
fn a_lettering_version_never_changes() {
    for set in LetterSet::ALL {
        let fresh = hash(set);
        let recorded = lettering(set).files;
        if recorded.is_empty() && std::env::var_os("UPDATE_LETTERING").is_some() {
            let file = path(set);
            let text = std::fs::read_to_string(&file).unwrap_or_default();
            let filled = text.replacen("\"files\": \"\"", &format!("\"files\": \"{fresh}\""), 1);
            if let Err(e) = std::fs::write(&file, filled) {
                panic!("can't write {file}: {e}");
            }
            continue;
        }
        assert!(
            recorded == fresh,
            "{}: the letter files of {} changed. A version experts have seen \
             never changes: put the change in a new version (\"Adding a \
             lettering version\" in tracing/README.md)",
            path(set),
            set.version(),
        );
    }
}

#[test]
fn every_version_has_its_own_files() {
    let hashes: Vec<String> = LetterSet::ALL.iter().map(|s| hash(*s)).collect();
    for (i, a) in hashes.iter().enumerate() {
        for b in &hashes[i + 1..] {
            assert_ne!(a, b);
        }
    }
}
