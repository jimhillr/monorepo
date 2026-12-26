//! Which pull requests the filter bar shows (pane decision 0007, item 8).
//! The rule is `pane_model::touched`; this reads what it needs: the merged
//! ones' folders from the snapshot, the rest from pane's Worker, and only
//! once something is narrowed.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use pane_model::scope;
use pane_model::touched::{self, PER_CALL, Touched, Touches};

use crate::{Loaded, approve::get_text};

/// The pull requests a page shows.
#[derive(Clone, PartialEq)]
pub enum Shown {
    /// Every one: nothing is narrowed.
    All,
    /// What they change is still being read.
    Reading,
    /// It couldn't be read, and why. The page shows every one and says so.
    Unread(String),
    /// Only these.
    Only(BTreeSet<u64>),
}

impl Shown {
    /// Whether the page shows pull request `number`.
    pub fn has(&self, number: u64) -> bool {
        match self {
            Shown::All | Shown::Unread(_) => true,
            Shown::Reading => false,
            Shown::Only(numbers) => numbers.contains(&number),
        }
    }
}

/// What [`use_shown`] gives a page.
#[derive(Clone, Copy, PartialEq)]
pub struct ShownPulls {
    pub shown: Memo<Shown>,
    read: Resource<Result<Touches, String>>,
}

impl ShownPulls {
    /// Read again what the open pull requests change: a push can change it.
    pub fn restart(&mut self) {
        self.read.restart();
    }
}

/// Ask the Worker what `numbers` change, a call at a time. One it leaves
/// out is unknown, so each number asked for has an answer.
async fn read(numbers: Vec<u64>) -> Result<Touches, String> {
    let mut found = Touches::new();
    for some in numbers.chunks(PER_CALL) {
        found.extend(touched::parse(
            &get_text(&touched::folders_url(some)).await?,
        )?);
    }
    for number in numbers {
        found.entry(number).or_insert_with(Touched::unknown);
    }
    Ok(found)
}

/// Which of `numbers` the filter bar shows, kept up as either changes.
pub fn use_shown(numbers: Memo<Vec<u64>>) -> ShownPulls {
    let scope = crate::scope::use_scope();
    let loaded = use_context::<Memo<Loaded>>();
    // The ones to ask about: none until something is narrowed, and never one
    // the snapshot knows. Another project chosen asks nothing again.
    let ask = use_memo(move || {
        if scope.read().is_all() {
            return Vec::new();
        }
        match &*loaded.read() {
            Some(Ok(s)) => numbers
                .read()
                .iter()
                .copied()
                .filter(|n| !s.landed.contains_key(n))
                .collect(),
            _ => Vec::new(),
        }
    });
    let read = use_resource(move || read(ask()));
    let shown = use_memo(move || {
        let scope = scope.read();
        if scope.is_all() {
            return Shown::All;
        }
        let loaded = loaded.read();
        let snapshot = match &*loaded {
            None => return Shown::Reading,
            Some(Err(_)) => return Shown::Unread("the repo snapshot didn't load.".to_owned()),
            Some(Ok(s)) => s,
        };
        let mut touches = match &*read.read() {
            None => return Shown::Reading,
            Some(Err(why)) => return Shown::Unread(why.clone()),
            Some(Ok(found)) => found.clone(),
        };
        // An answer from before the numbers changed: the next is coming.
        if ask.read().iter().any(|n| !touches.contains_key(n)) {
            return Shown::Reading;
        }
        let numbers = numbers.read();
        for number in numbers.iter() {
            if let Some(landed) = snapshot.landed.get(number) {
                touches.insert(*number, landed.clone());
            }
        }
        Shown::Only(scope.pulls(&numbers, &touches, &scope::choices(snapshot)))
    });
    ShownPulls { shown, read }
}

/// Above a list of pull requests: that what they change is being read, or
/// that it couldn't be, so the list is all of them.
#[component]
pub fn ShownNote(shown: Shown) -> Element {
    match shown {
        Shown::All | Shown::Only(_) => rsx! {},
        Shown::Reading => rsx! {
            p { class: "muted", role: "status", "Finding the pull requests in the projects shown…" }
        },
        Shown::Unread(why) => rsx! {
            crate::NotNarrowed {
                what: "Pull requests",
                why: "pane couldn't read what they change ({why.trim_end_matches('.')}).",
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_shows_unless_it_is_narrowed_or_still_being_read() {
        assert!(Shown::All.has(1));
        assert!(Shown::Unread("no answer".to_owned()).has(1));
        assert!(!Shown::Reading.has(1));
        let only = Shown::Only([1].into());
        assert!(only.has(1));
        assert!(!only.has(2));
    }
}
