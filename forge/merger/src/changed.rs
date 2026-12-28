//! Which files a landing changed: the old main's tree against the new
//! one's, name by name, with no file contents. The event hub is told
//! ([`crate::outbox`]), so a deploy knows which targets a landing touches.
//!
//! Pure and resumable, like [`crate::trees`]: [`diff`] works from the trees
//! it has. A folder it can't look into yet is in `paths` as the folder, so
//! stopping early says too much and never too little.

use std::collections::HashMap;
use std::hash::BuildHasher;

use events_envelope::Paths;

use crate::trees::Entry;
use crate::wire::Id;

/// Rounds of reading trees: one for each folder level of the deepest file.
pub const ROUNDS: usize = 8;
/// Trees read for one landing at most. On GitHub each is a call; git sends
/// a round's trees in one.
#[must_use]
pub fn most_trees(by_git: bool) -> usize {
    if by_git { 400 } else { 60 }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Diff {
    /// Files added, changed or removed, and `folder/` for one not read.
    pub paths: Vec<String>,
    /// The trees that would say more.
    pub need: Vec<Id>,
}

impl Diff {
    /// The paths as an event holds them; `None` when nothing narrower than
    /// the whole repository is known.
    #[must_use]
    pub fn told(self) -> Option<Vec<String>> {
        Paths::fitting(self.paths).map(Vec::from)
    }
}

/// Compares the root trees `old` and `new`, using the trees in `have`.
#[must_use]
pub fn diff<S: BuildHasher>(old: Id, new: Id, have: &HashMap<Id, Vec<Entry>, S>) -> Diff {
    let mut out = Diff::default();
    // Folders left to compare: the path, and its tree before and after.
    let mut folders = vec![(String::new(), Some(old), Some(new))];
    while let Some((path, before, after)) = folders.pop() {
        if before == after {
            continue;
        }
        let missing = [before, after]
            .into_iter()
            .flatten()
            .filter(|id| !have.contains_key(id));
        let known = out.need.len();
        out.need.extend(missing);
        if out.need.len() > known {
            out.paths.push(path);
            continue;
        }
        let entries = |id: Option<Id>| id.and_then(|id| have.get(&id)).into_iter().flatten();
        let mut names: HashMap<&[u8], [Option<&Entry>; 2]> = HashMap::new();
        for e in entries(before) {
            names.entry(&e.name).or_default()[0] = Some(e);
        }
        for e in entries(after) {
            names.entry(&e.name).or_default()[1] = Some(e);
        }
        for (name, sides) in names {
            let [was, is] = sides;
            if was.map(|e| (&e.mode, e.id)) == is.map(|e| (&e.mode, e.id)) {
                continue;
            }
            // A name that isn't UTF-8 has a `\u{fffd}` here, which an event
            // doesn't allow, so it is told as its folder.
            let here = format!("{path}{}", String::from_utf8_lossy(name));
            let folder = |e: Option<&Entry>| e.filter(|e| e.is_dir()).map(|e| e.id);
            let (was_in, is_in) = (folder(was), folder(is));
            if was.is_some_and(|e| !e.is_dir()) || is.is_some_and(|e| !e.is_dir()) {
                out.paths.push(here.clone());
            }
            if was_in.is_some() || is_in.is_some() {
                folders.push((format!("{here}/"), was_in, is_in));
            }
        }
    }
    out.paths.sort_unstable();
    out.need.sort_unstable();
    out.need.dedup();
    out
}

#[cfg(test)]
#[path = "changed_tests.rs"]
mod tests;
