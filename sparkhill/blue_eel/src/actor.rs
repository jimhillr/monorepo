//! Who is using Blue Eel right now, and which views the left bar lists for
//! them (sparkhill decision 0007, items 1 and 2).
//!
//! The actor comes from what this page load already knows: a guardian's
//! timed learner session ([`Phase`]) and an expert's sign-in on the
//! `/experts` page. It only decides what the app shows; the Worker still
//! checks every call (standards decision 0044).

use crate::Route;
use crate::learner_session::Phase;

/// The role the header's chip names, with the person's name where Blue Eel
/// has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Actor {
    /// Nobody is signed in: practice stays on this device (decision 0004).
    Guest,
    /// A guardian signed in on this device, with no learner practicing.
    Guardian,
    /// A learner's timed session is running (decision 0006 item 4).
    Learner { name: String },
    /// A domain expert signed in on `/experts`.
    Expert { name: String },
    /// The admin signed in on `/experts`.
    Admin { name: String },
}

/// The roles a signed-in expert holds, as the experts' pages read them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpertRole {
    pub name: String,
    pub admin: bool,
}

impl Actor {
    /// Every role open on this device right now, the default one first.
    /// A learner session hides every other role until it ends.
    #[must_use]
    pub fn open(phase: &Phase, expert: Option<&ExpertRole>) -> Vec<Actor> {
        if let Phase::Locked { session, .. } = phase {
            return vec![Actor::Learner {
                name: session.nickname.clone(),
            }];
        }
        let mut open = Vec::new();
        if let Some(expert) = expert {
            open.push(if expert.admin {
                Actor::Admin {
                    name: expert.name.clone(),
                }
            } else {
                Actor::Expert {
                    name: expert.name.clone(),
                }
            });
        }
        if matches!(phase, Phase::Choosing { .. } | Phase::Unlocked { .. }) {
            open.push(Actor::Guardian);
        }
        if open.is_empty() {
            open.push(Actor::Guest);
        }
        open
    }

    /// The role picked from `open`: the one named `chosen`, if it is still
    /// open, or else the first.
    #[must_use]
    pub fn pick(open: &[Actor], chosen: Option<&str>) -> Actor {
        open.iter()
            .find(|a| Some(a.role()) == chosen)
            .or_else(|| open.first())
            .cloned()
            .unwrap_or(Actor::Guest)
    }

    /// The role's word, as the chip shows it above the name.
    #[must_use]
    pub fn role(&self) -> &'static str {
        match self {
            Actor::Guest => "This device",
            Actor::Guardian => "Guardian",
            Actor::Learner { .. } => "Learner",
            Actor::Expert { .. } => "Expert",
            Actor::Admin { .. } => "Admin",
        }
    }

    /// The name under the role: the person's, or a word for who it is.
    #[must_use]
    pub fn name(&self) -> String {
        match self {
            Actor::Guest => "Guest".into(),
            Actor::Guardian => "Grown-up".into(),
            Actor::Learner { name } | Actor::Expert { name } | Actor::Admin { name } => {
                if name.trim().is_empty() {
                    self.role().into()
                } else {
                    name.clone()
                }
            }
        }
    }

    /// The letter or picture in the chip's circle.
    #[must_use]
    pub fn initial(&self) -> String {
        self.name()
            .chars()
            .next()
            .map(|c| c.to_uppercase().collect())
            .unwrap_or_default()
    }

    /// Whether someone is signed in, so the chip offers Sign out.
    #[must_use]
    pub fn signed_in(&self) -> bool {
        !matches!(self, Actor::Guest | Actor::Learner { .. })
    }

    /// The left bar's sections for this role (decision 0007 item 2), in
    /// order. Phase 1 keeps each role's practice levels and the Practice
    /// settings page; phases 2 and 3 give guardians, learners and experts
    /// their own views.
    #[must_use]
    pub fn sections(&self) -> Vec<Section> {
        let practice = Section {
            title: "Practice",
            views: vec![View::Letter, View::Word, View::Capital],
        };
        let practice_and_settings = Section {
            title: "Practice",
            views: vec![View::Letter, View::Word, View::Capital, View::Settings],
        };
        match self {
            Actor::Learner { .. } => vec![practice],
            Actor::Guest => vec![
                practice_and_settings,
                Section {
                    title: "Grown-ups",
                    views: vec![View::Experts],
                },
            ],
            Actor::Guardian => vec![
                Section {
                    title: "Guardian",
                    views: vec![View::Settings],
                },
                practice,
            ],
            Actor::Expert { .. } | Actor::Admin { .. } => vec![
                Section {
                    title: self.role(),
                    views: vec![View::Experts],
                },
                practice_and_settings,
            ],
        }
    }
}

/// One heading in the left bar and the views under it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    pub title: &'static str,
    pub views: Vec<View>,
}

/// A place the left bar links to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Letter,
    Word,
    Capital,
    Settings,
    Experts,
}

impl View {
    #[must_use]
    pub fn route(self) -> Route {
        match self {
            View::Letter => Route::Letter {},
            View::Word => Route::Word {},
            View::Capital => Route::Capital {},
            View::Settings => Route::PracticeSettings {},
            View::Experts => Route::Experts {},
        }
    }

    /// Its name in the left bar. The levels keep the live app's names.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            View::Letter => "Letter Practice",
            View::Word => "Word Practice",
            View::Capital => "Capital Practice",
            View::Settings => "Practice settings",
            View::Experts => "Experts",
        }
    }

    /// The line under its name.
    #[must_use]
    pub fn caption(self) -> &'static str {
        match self {
            View::Letter => "Practice writing individual letters with assistance or freeform",
            View::Word => "Practice combining letters to form complete words",
            View::Capital => "Practice writing capital letters",
            View::Settings => "Who is practicing, what and how",
            View::Experts => "For Blue Eel's domain experts and its admin",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learner_session::{Page, Session};

    fn session() -> Session {
        Session {
            learner: "l1".into(),
            nickname: "Ava".into(),
            avatar: "fox".into(),
            ends_at: 10,
        }
    }

    fn views(actor: &Actor) -> Vec<View> {
        actor.sections().into_iter().flat_map(|s| s.views).collect()
    }

    #[test]
    fn nobody_signed_in_is_a_guest_with_practice_settings() {
        let open = Actor::open(&Phase::Off, None);
        assert_eq!(open, vec![Actor::Guest]);
        let guest = Actor::pick(&open, None);
        assert_eq!(
            (guest.role(), guest.name().as_str()),
            ("This device", "Guest")
        );
        assert!(!guest.signed_in());
        assert!(views(&guest).contains(&View::Settings));
        assert!(views(&guest).contains(&View::Experts));
    }

    #[test]
    fn a_learner_session_hides_every_other_role_and_their_views() {
        let phase = Phase::Locked {
            session: session(),
            token: None,
        };
        let expert = ExpertRole {
            name: "Rivera".into(),
            admin: false,
        };
        let open = Actor::open(&phase, Some(&expert));
        assert_eq!(open, vec![Actor::Learner { name: "Ava".into() }]);
        let learner = Actor::pick(&open, Some("Expert"));
        assert_eq!(learner.role(), "Learner");
        assert!(!learner.signed_in());
        assert_eq!(
            views(&learner),
            vec![View::Letter, View::Word, View::Capital]
        );
    }

    #[test]
    fn an_adult_with_two_roles_picks_one_and_falls_back_to_the_first() {
        let phase = Phase::Choosing {
            token: "t".into(),
            page: Page::default(),
        };
        let admin = ExpertRole {
            name: "Jim".into(),
            admin: true,
        };
        let open = Actor::open(&phase, Some(&admin));
        assert_eq!(open.len(), 2);
        assert_eq!(Actor::pick(&open, None).role(), "Admin");
        assert_eq!(Actor::pick(&open, Some("Guardian")), Actor::Guardian);
        assert_eq!(Actor::pick(&open, Some("Learner")).role(), "Admin");
        assert_eq!(views(&Actor::pick(&open, None))[0], View::Experts);
        assert_eq!(views(&Actor::Guardian)[0], View::Settings);
    }

    #[test]
    fn a_blank_name_shows_the_role_and_every_view_has_words() {
        let expert = Actor::Expert { name: " ".into() };
        assert_eq!(expert.name(), "Expert");
        assert_eq!(expert.initial(), "E");
        for view in [
            View::Letter,
            View::Word,
            View::Capital,
            View::Settings,
            View::Experts,
        ] {
            assert!(!view.name().is_empty() && !view.caption().is_empty());
        }
    }
}
