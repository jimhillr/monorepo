//! The pictures a learner taps to start (sparkhill decision 0006 item 1).
//! A guardian picks one for each learner in the management app; Blue Eel
//! shows it in a learner session a guardian starts on the tablet. The API Worker keeps only the name
//! (`src/guardians/check.rs`), and a test in the management app keeps the
//! two lists the same through `tests/guardians-wire.json`.
//!
//! Each picture is drawn in the jimhillr icon set (`design_system/icons`,
//! its animals), not an emoji: emoji look different on every device, and
//! none of them is an eel.

use design_system_icons::IconName;

/// One picture: the name the Worker keeps, the drawing shown, and what it
/// is called aloud.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Avatar {
    pub name: &'static str,
    pub icon: IconName,
    pub label: &'static str,
}

/// Every picture, in the order the guardian is offered them.
pub const AVATARS: [Avatar; 10] = [
    Avatar {
        name: "eel",
        icon: IconName::Eel,
        label: "Eel",
    },
    Avatar {
        name: "otter",
        icon: IconName::Otter,
        label: "Otter",
    },
    Avatar {
        name: "owl",
        icon: IconName::Owl,
        label: "Owl",
    },
    Avatar {
        name: "fox",
        icon: IconName::Fox,
        label: "Fox",
    },
    Avatar {
        name: "turtle",
        icon: IconName::Turtle,
        label: "Turtle",
    },
    Avatar {
        name: "bee",
        icon: IconName::Bee,
        label: "Bee",
    },
    Avatar {
        name: "cat",
        icon: IconName::Cat,
        label: "Cat",
    },
    Avatar {
        name: "dog",
        icon: IconName::Dog,
        label: "Dog",
    },
    Avatar {
        name: "frog",
        icon: IconName::Frog,
        label: "Frog",
    },
    Avatar {
        name: "whale",
        icon: IconName::Whale,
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
                    .all(|b| b.name != a.name && b.icon != a.icon)
            );
        }
        assert_eq!(avatar("dragon"), None);
    }

    #[test]
    fn every_picture_is_drawn_as_the_animal_it_names() {
        for a in AVATARS {
            assert_eq!(a.icon.name(), a.name);
            assert!(!a.icon.label().is_empty());
        }
    }
}
