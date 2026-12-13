//! The pictures a learner taps to start (sparkhill decision 0006 item 1).
//! A guardian picks one for each learner in the management app; Blue Eel
//! shows it in a learner session a guardian starts on the tablet. The management Worker keeps only the name
//! (`src/guardians/check.rs`), and a test in the management app keeps the
//! two lists the same through `tests/guardians-wire.json`.

/// One picture: the name the Worker keeps, the emoji drawn, and what it
/// is called aloud.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Avatar {
    pub name: &'static str,
    pub emoji: &'static str,
    pub label: &'static str,
}

/// Every picture, in the order the guardian is offered them.
pub const AVATARS: [Avatar; 10] = [
    Avatar {
        name: "eel",
        emoji: "\u{1f40d}",
        label: "Eel",
    },
    Avatar {
        name: "otter",
        emoji: "\u{1f9a6}",
        label: "Otter",
    },
    Avatar {
        name: "owl",
        emoji: "\u{1f989}",
        label: "Owl",
    },
    Avatar {
        name: "fox",
        emoji: "\u{1f98a}",
        label: "Fox",
    },
    Avatar {
        name: "turtle",
        emoji: "\u{1f422}",
        label: "Turtle",
    },
    Avatar {
        name: "bee",
        emoji: "\u{1f41d}",
        label: "Bee",
    },
    Avatar {
        name: "cat",
        emoji: "\u{1f431}",
        label: "Cat",
    },
    Avatar {
        name: "dog",
        emoji: "\u{1f436}",
        label: "Dog",
    },
    Avatar {
        name: "frog",
        emoji: "\u{1f438}",
        label: "Frog",
    },
    Avatar {
        name: "whale",
        emoji: "\u{1f433}",
        label: "Whale",
    },
];

/// The picture called `name`, if there is one.
#[must_use]
pub fn avatar(name: &str) -> Option<Avatar> {
    AVATARS.into_iter().find(|a| a.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_has_one_name() {
        for (i, a) in AVATARS.iter().enumerate() {
            assert_eq!(avatar(a.name), Some(*a));
            assert!(
                AVATARS[i + 1..]
                    .iter()
                    .all(|b| b.name != a.name && b.emoji != a.emoji)
            );
        }
        assert_eq!(avatar("dragon"), None);
    }
}
