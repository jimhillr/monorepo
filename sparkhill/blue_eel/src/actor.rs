//! Who is using Blue Eel right now, and which views the left bar lists for
//! them (sparkhill decision 0007, items 1 and 2).
//!
//! The actor comes from what this page load already knows: a guardian's
//! timed learner session ([`Phase`]) and an expert's sign-in on the
//! `/experts` page. It only decides what the app shows; the Worker still
//! checks every call (standards decision 0044).
//!
//! The role picked from the chip is kept on the device under [`ROLE_KEY`]
//! (a word, no personal data), so the next page load opens as it, if it
//! is still open there (item 1).

use crate::Route;
use crate::learner_session::Phase;
use crate::progress::js_string;
use sparkhill_tracing::avatars::avatar;

/// `localStorage` key for the role last picked from the chip.
pub const ROLE_KEY: &str = "blueeel.role";

/// JavaScript that returns the role last picked on this device, or "".
#[must_use]
pub fn load_role_js() -> String {
    format!(
        "try {{ return localStorage.getItem({}) || ''; }} catch (e) {{ return ''; }}",
        js_string(ROLE_KEY)
    )
}

/// JavaScript that keeps `role` as the one picked on this device.
#[must_use]
pub fn save_role_js(role: &str) -> String {
    format!(
        "try {{ localStorage.setItem({}, {}); }} catch (e) {{}}",
        js_string(ROLE_KEY),
        js_string(role)
    )
}

/// The role the header's chip names, with the person's name where Blue Eel
/// has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Actor {
    /// Nobody is signed in: practice stays on this device (decision 0004).
    Guest,
    /// A guardian signed in on this device, with no learner practicing.
    Guardian,
    /// A learner's timed session is running (decision 0006 item 4), with
    /// the name and picture their guardian gave them.
    Learner { name: String, avatar: String },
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
                avatar: session.avatar.clone(),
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
            Actor::Learner { name, .. } | Actor::Expert { name } | Actor::Admin { name } => {
                if name.trim().is_empty() {
                    self.role().into()
                } else {
                    name.clone()
                }
            }
        }
    }

    /// The letter or picture in the chip's circle: a learner's picture,
    /// or the first letter of the name.
    #[must_use]
    pub fn initial(&self) -> String {
        if let Actor::Learner { avatar: name, .. } = self
            && let Some(picture) = avatar(name)
        {
            return picture.emoji.to_string();
        }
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
    /// order. A learner has none: their session is only practice (item 5).
    /// An expert's views are their own (phase 3): the experts' modes are
    /// in their Practice lab, not in Practice settings.
    #[must_use]
    pub fn sections(&self) -> Vec<Section> {
        let expert = Section {
            title: "Expert",
            views: View::EXPERT.to_vec(),
        };
        match self {
            Actor::Learner { .. } => Vec::new(),
            Actor::Guest => vec![
                Section {
                    title: "Practice",
                    views: vec![View::Letter, View::Word, View::Capital, View::Settings],
                },
                Section {
                    title: "Grown-ups",
                    views: vec![View::GrownUps, View::SignIn],
                },
            ],
            Actor::Guardian => vec![Section {
                title: "Guardian",
                views: vec![View::StartSession, View::MyLearners, View::Sharing],
            }],
            Actor::Expert { .. } => vec![expert],
            Actor::Admin { .. } => vec![
                Section {
                    title: "Admin",
                    views: vec![View::Experts],
                },
                expert,
            ],
        }
    }

    /// Where this role starts after signing in: the admin on Experts, an
    /// expert on the learners shared with them, anyone else at home.
    #[must_use]
    pub fn first_route(&self) -> Route {
        self.sections()
            .first()
            .and_then(|s| s.views.first())
            .map_or(Route::Home {}, |v| v.route())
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
    /// The admin's page that appoints the experts (also where an expert
    /// signs in).
    Experts,
    /// What an account adds (sparkhill decision 0008 item 9).
    GrownUps,
    SignIn,
    StartSession,
    MyLearners,
    Sharing,
    /// The expert's views (decision 0007 item 2).
    SharedLearners,
    Tracings,
    Feedback,
    Lettering,
    ContactSheets,
    SetupLinks,
    PracticeLab,
}

impl View {
    /// An expert's views, in the left bar's order (decision 0007 item 2).
    pub const EXPERT: [View; 7] = [
        View::SharedLearners,
        View::Tracings,
        View::Feedback,
        View::Lettering,
        View::ContactSheets,
        View::SetupLinks,
        View::PracticeLab,
    ];

    /// Every view, for the tests that check each has words and a route.
    #[cfg(test)]
    pub const ALL: [View; 17] = [
        View::Letter,
        View::Word,
        View::Capital,
        View::Settings,
        View::Experts,
        View::GrownUps,
        View::SignIn,
        View::StartSession,
        View::MyLearners,
        View::Sharing,
        View::SharedLearners,
        View::Tracings,
        View::Feedback,
        View::Lettering,
        View::ContactSheets,
        View::SetupLinks,
        View::PracticeLab,
    ];

    #[must_use]
    pub fn route(self) -> Route {
        match self {
            View::Letter => Route::Letter {},
            View::Word => Route::Word {},
            View::Capital => Route::Capital {},
            View::Settings => Route::PracticeSettings {},
            View::Experts => Route::Experts {},
            View::GrownUps => Route::GrownUps {},
            View::SignIn => Route::SignIn {},
            View::StartSession => Route::StartSession {},
            View::MyLearners => Route::MyLearners {},
            View::Sharing => Route::Sharing {},
            View::SharedLearners => Route::SharedLearners {},
            View::Tracings => Route::Tracings {},
            View::Feedback => Route::Feedback {},
            View::Lettering => Route::Lettering {},
            View::ContactSheets => Route::ContactSheets {},
            View::SetupLinks => Route::SetupLinks {},
            View::PracticeLab => Route::PracticeLab {},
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
            View::GrownUps => "What an account adds",
            View::SignIn => "Sign in",
            View::StartSession => "Start a session",
            View::MyLearners => "My learners",
            View::Sharing => "Sharing",
            View::SharedLearners => "Learners shared with me",
            View::Tracings => "Tracings",
            View::Feedback => "Feedback",
            View::Lettering => "Letters",
            View::ContactSheets => "Contact sheets",
            View::SetupLinks => "Setup links",
            View::PracticeLab => "Practice lab",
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
            View::Experts => "Appoint Blue Eel's domain experts",
            View::GrownUps => "For parents, educators and experts",
            View::SignIn => "For a guardian, or one of Blue Eel's experts",
            View::StartSession => "Who practices, what, and for how long",
            View::MyLearners => "Add learners and invite another guardian",
            View::Sharing => "Share a learner's practice with an expert",
            View::SharedLearners => "Practice that learners' guardians shared with you",
            View::Tracings => "Upload tracings for the check's scorecard",
            View::Feedback => "Every note on every letter",
            View::Lettering => "Each letter at each lettering version",
            View::ContactSheets => "Every letter on one sheet, to print",
            View::SetupLinks => "A link that sets a learner's modes",
            View::PracticeLab => "Try the experts' modes on this device",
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
        assert!(views(&guest).contains(&View::SignIn));
        // The grown-ups are invited to what an account adds (decision 0008
        // item 9), after the practice views.
        assert_eq!(
            guest.sections()[1].views,
            vec![View::GrownUps, View::SignIn]
        );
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
        assert_eq!(
            open,
            vec![Actor::Learner {
                name: "Ava".into(),
                avatar: "fox".into()
            }]
        );
        let learner = Actor::pick(&open, Some("Expert"));
        assert_eq!(learner.role(), "Learner");
        assert!(!learner.signed_in());
        // Only practice: no left bar at all (decision 0007 item 5).
        assert!(views(&learner).is_empty());
        assert_eq!(
            learner.initial(),
            avatar("fox")
                .map(|a| a.emoji.to_string())
                .unwrap_or_default()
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
        let admin = Actor::pick(&open, None);
        assert_eq!(views(&admin)[0], View::Experts);
        assert_eq!(admin.first_route(), Route::Experts {});
        // Then every expert view, and no practice or settings.
        assert_eq!(views(&admin)[1..], View::EXPERT);
        assert!(!views(&admin).contains(&View::Settings));
        assert_eq!(
            views(&Actor::Guardian),
            vec![View::StartSession, View::MyLearners, View::Sharing]
        );
    }

    #[test]
    fn a_blank_name_shows_the_role_and_every_view_has_words() {
        let expert = Actor::Expert { name: " ".into() };
        assert_eq!(expert.name(), "Expert");
        assert_eq!(expert.initial(), "E");
        for view in View::ALL {
            assert!(!view.name().is_empty() && !view.caption().is_empty());
        }
    }

    #[test]
    fn an_expert_sees_only_their_own_views_in_the_designs_order() {
        let expert = Actor::Expert { name: "Ana".into() };
        assert_eq!(views(&expert), View::EXPERT);
        assert_eq!(
            View::EXPERT.map(View::name),
            [
                "Learners shared with me",
                "Tracings",
                "Feedback",
                "Letters",
                "Contact sheets",
                "Setup links",
                "Practice lab",
            ]
        );
        // The experts' modes are in the Practice lab, not Practice settings
        // (decision 0007 item 3), and no expert gets the admin's Experts.
        assert!(!views(&expert).contains(&View::Settings));
        assert!(!views(&expert).contains(&View::Experts));
        assert_eq!(expert.first_route(), Route::SharedLearners {});
        assert_eq!(Actor::Guest.first_route(), Route::Letter {});
    }

    #[test]
    fn every_view_has_its_own_address() {
        let mut routes: Vec<String> = View::ALL.iter().map(|v| v.route().to_string()).collect();
        routes.sort();
        routes.dedup();
        assert_eq!(routes.len(), View::ALL.len());
    }

    #[test]
    fn the_role_picked_is_kept_as_a_word_on_the_device() {
        assert!(load_role_js().contains("blueeel.role"));
        let save = save_role_js("Guardian");
        assert!(save.contains("blueeel.role") && save.contains("Guardian"));
    }
}
