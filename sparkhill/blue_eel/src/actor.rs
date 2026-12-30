//! Who is using Blue Eel right now, and which views the left bar lists for
//! them (sparkhill decision 0007, items 1 and 2).
//!
//! The actor comes from what this page load already knows: a guardian's
//! timed learner session ([`Phase`]) and the signed-in account, whose
//! roles the API Worker named after the one sign-in ([`Account`], sparkhill
//! decision 0008 item 3), never the button that was pressed. It only
//! decides what the app shows; the Worker still checks every call
//! (standards decision 0044).
//!
//! The role picked from the chip is kept on the device under [`ROLE_KEY`]
//! (a word, no personal data), so the next page load opens as it, if it
//! is still open there (item 1).

use crate::Route;
use crate::account::{Account, Role};
use crate::learner_session::Phase;

/// `localStorage` key for the role last picked from the chip.
pub const ROLE_KEY: &str = "blueeel.role";

/// The call that returns the role last picked on this device, or "".
#[must_use]
pub fn load_role_js() -> String {
    crate::device::local_get(ROLE_KEY)
}

/// The call that keeps `role` as the one picked on this device.
#[must_use]
pub fn save_role_js(role: &str) -> String {
    crate::device::local_set(ROLE_KEY, role)
}

/// The role the header's chip names, with the person's name where Blue Eel
/// has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Actor {
    /// Nobody is signed in: practice stays on this device (decision 0004).
    Guest,
    /// A guardian signed in on this device, with no learner practicing.
    Guardian,
    /// A signed-in account holding no role Blue Eel has pages for yet: a
    /// new account, which the welcome page asks what brings it here
    /// (decision 0008 item 4). `name` is its verified email, if any.
    Account { name: String },
    /// A learner's timed session is running (decision 0006 item 4), with
    /// the name and picture their guardian gave them.
    Learner { name: String, avatar: String },
    /// A domain expert the admin appointed.
    /// `start_here` while Start here is in their left bar (expert
    /// feedback phase 3).
    Expert { name: String, start_here: bool },
    /// Someone who teaches (sparkhill decision 0008 item 6): their
    /// programs, and the learners families share with them.
    Educator { name: String },
    /// Blue Eel's admin.
    Admin { name: String },
}

impl Actor {
    /// Every role open on this device right now, the default one first:
    /// each role the signed-in `account` holds (or picked on the welcome
    /// page), in the Worker's order. A learner session hides every other
    /// role until it ends; a guardian who turned guardian features back on
    /// during one is a guardian.
    #[must_use]
    pub fn open(phase: &Phase, account: Option<&Account>) -> Vec<Actor> {
        if let Phase::Locked { session, .. } = phase {
            return vec![Actor::Learner {
                name: session.nickname.clone(),
                avatar: session.avatar.clone(),
            }];
        }
        // The class's pictures on a teacher's tablet: only the class shows.
        if let Phase::Picking { class, .. } = phase {
            return vec![Actor::Learner {
                name: class.name.clone(),
                avatar: String::new(),
            }];
        }
        let mut open = Vec::new();
        if let Some(account) = account {
            let name = account.name();
            if account.holds(Role::Admin) {
                open.push(Actor::Admin { name });
            } else if account.holds(Role::Expert) {
                open.push(Actor::Expert {
                    name,
                    start_here: account.start_here,
                });
            }
            if account.offers(Role::Guardian) {
                open.push(Actor::Guardian);
            }
            if account.offers(Role::Educator) {
                open.push(Actor::Educator {
                    name: account.name(),
                });
            }
        }
        // Whoever turned the grown-up's features back on during a session.
        match phase {
            Phase::Unlocked { session, .. } if session.school => {
                if !open.iter().any(|a| matches!(a, Actor::Educator { .. })) {
                    open.push(Actor::Educator {
                        name: String::new(),
                    });
                }
            }
            Phase::Unlocked { .. } if !open.contains(&Actor::Guardian) => {
                open.push(Actor::Guardian);
            }
            _ => {}
        }
        if open.is_empty() {
            open.push(match account {
                Some(account) => Actor::Account {
                    name: account.name(),
                },
                None => Actor::Guest,
            });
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
            Actor::Guardian => Role::Guardian.name(),
            Actor::Account { .. } => "Signed in",
            Actor::Learner { .. } => "Learner",
            Actor::Expert { .. } => Role::Expert.name(),
            Actor::Educator { .. } => Role::Educator.name(),
            Actor::Admin { .. } => Role::Admin.name(),
        }
    }

    /// The name under the role: the person's, or a word for who it is.
    #[must_use]
    pub fn name(&self) -> String {
        match self {
            Actor::Guest => "Guest".into(),
            Actor::Guardian => "Grown-up".into(),
            Actor::Learner { name, .. }
            | Actor::Account { name }
            | Actor::Expert { name, .. }
            | Actor::Educator { name }
            | Actor::Admin { name } => {
                if name.trim().is_empty() {
                    self.role().into()
                } else {
                    name.clone()
                }
            }
        }
    }

    /// The letter in the chip's circle: the first letter of the name. A
    /// learner's chip draws their picture there instead
    /// (`components/actor_chip.rs`) when it has one.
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

    /// The left bar's sections for this role (decision 0007 item 2, as
    /// decision 0008 item 9 changed it), in order. A learner has none:
    /// their session is only practice (item 5). An expert's views are
    /// their own (phase 3): the experts' modes are in their Practice lab,
    /// not in Practice settings. A guardian's bar leads with their home,
    /// My learners.
    #[must_use]
    pub fn sections(&self) -> Vec<Section> {
        let expert = Section {
            title: "Expert",
            views: View::EXPERT.to_vec(),
        };
        match self {
            Actor::Learner { .. } => Vec::new(),
            // `../blue_eel_cloudflare/tests/config.rs` reads a guest's views
            // from here, up to the next arm, for llms.txt.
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
                views: vec![
                    View::MyLearners,
                    View::StartSession,
                    View::Sharing,
                    View::Data,
                ],
            }],
            Actor::Account { .. } => {
                let mut sections = vec![Section {
                    title: "Get started",
                    views: vec![View::Welcome],
                }];
                sections.extend(Actor::Guest.sections().into_iter().take(1));
                sections
            }
            // A new expert's bar leads with Start here until they hide it.
            Actor::Expert { start_here, .. } => {
                let mut expert = expert;
                if *start_here {
                    expert.views.insert(0, View::StartHere);
                }
                vec![expert]
            }
            // An educator's home is My class; Practice settings and the
            // practice pages are where a program is tried.
            Actor::Educator { .. } => vec![
                Section {
                    title: "Educator",
                    views: vec![View::MyClass],
                },
                Section {
                    title: "Practice",
                    views: vec![View::Letter, View::Word, View::Capital, View::Settings],
                },
            ],
            Actor::Admin { .. } => vec![
                Section {
                    title: "Admin",
                    views: vec![
                        View::AdminInbox,
                        View::Experts,
                        View::Usage,
                        View::Flags,
                        View::AgentAccess,
                        View::SupportInbox,
                        View::FeedbackInbox,
                    ],
                },
                expert,
            ],
        }
    }

    /// This role's home (decision 0008 item 9): the admin on Inbox, an
    /// expert on Start here until they hide it and then on what Blue Eel
    /// asks them, a guardian on My learners,
    /// a new account on the welcome page, a guest on Letter Practice.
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
    /// The admin's home: how many wait in each inbox (standards decision
    /// 0055 item 8).
    AdminInbox,
    /// The admin's page that appoints the experts (also where an expert
    /// signs in).
    Experts,
    /// The admin's per-user flags (auth_sdk decision 0007).
    Flags,
    /// How much Blue Eel is used (sparkhill decision 0010).
    Usage,
    /// The admin's Support and Feedback inbox (user feedback phase 6).
    SupportInbox,
    FeedbackInbox,
    /// The admin's and testers' personas (auth_sdk decision 0007 item 5),
    /// in the left bar's Testing section.
    Personas,
    /// What agents ask the admin to read (feedback decision 0001 item 4).
    AgentAccess,
    /// What an account adds (sparkhill decision 0008 item 9).
    GrownUps,
    SignIn,
    /// A signed-in account's one question, and Add a role (decision 0008
    /// item 4).
    Welcome,
    StartSession,
    MyLearners,
    Sharing,
    /// Everything kept about each learner (decision 0006 item 7).
    Data,
    /// An educator's home (decision 0008 item 6).
    MyClass,
    /// The expert's views (decision 0007 item 2).
    /// What a new expert does first, until they hide it (expert feedback
    /// phase 3).
    StartHere,
    /// What Blue Eel asks its experts (expert feedback phase 1).
    Questions,
    SharedLearners,
    Tracings,
    Feedback,
    Lettering,
    ContactSheets,
    SetupLinks,
    PracticeLab,
}

impl View {
    /// An expert's views, in the left bar's order (decision 0007 item 2),
    /// after Start here while that is there.
    pub const EXPERT: [View; 8] = [
        View::Questions,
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
    pub const ALL: &[View] = &[
        View::Personas,
        View::Letter,
        View::Word,
        View::Capital,
        View::Settings,
        View::AdminInbox,
        View::Experts,
        View::Flags,
        View::Usage,
        View::AgentAccess,
        View::SupportInbox,
        View::FeedbackInbox,
        View::GrownUps,
        View::SignIn,
        View::Welcome,
        View::StartSession,
        View::MyLearners,
        View::Sharing,
        View::Data,
        View::MyClass,
        View::StartHere,
        View::Questions,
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
            View::AdminInbox => Route::AdminInbox {},
            View::Experts => Route::Experts {},
            View::Flags => Route::Flags {},
            View::Usage => Route::Usage {},
            View::SupportInbox => Route::SupportInbox {},
            View::FeedbackInbox => Route::FeedbackInbox {},
            View::Personas => Route::Personas {},
            View::AgentAccess => Route::AgentAccess {
                code: String::new(),
            },
            View::GrownUps => Route::GrownUps {},
            View::SignIn => Route::SignIn {},
            View::Welcome => Route::Welcome {},
            View::StartSession => Route::StartSession {},
            View::MyLearners => Route::MyLearners {},
            View::Sharing => Route::Sharing {},
            View::Data => Route::Data {},
            View::MyClass => Route::MyClass {},
            View::StartHere => Route::StartHere {},
            View::Questions => Route::Questions {},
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
            View::AdminInbox => "Inbox",
            View::Experts => "Experts",
            View::Flags => "Flags",
            View::Usage => "Usage",
            View::SupportInbox => "Support",
            View::FeedbackInbox => "People's feedback",
            View::Personas => "Personas",
            View::AgentAccess => "Agent access",
            View::GrownUps => "What an account adds",
            View::SignIn => "Sign in",
            View::Welcome => "Add a role",
            View::StartSession => "Start a session",
            View::MyLearners => "My learners",
            View::Sharing => "Sharing",
            View::Data => "Data",
            View::MyClass => "My class",
            View::StartHere => "Start here",
            View::Questions => "Questions",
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
            View::AdminInbox => "What waits for you",
            View::Experts => "Appoint Blue Eel's domain experts",
            View::Flags => "Turn features on for everyone or a few",
            View::Usage => "How many people use Blue Eel, and what broke",
            View::SupportInbox => "Answer what grown-ups ask",
            View::FeedbackInbox => "Read what people send",
            View::Personas => "See Blue Eel as someone else, on sample data",
            View::AgentAccess => "Let an agent read the experts' feedback",
            View::GrownUps => "For parents, educators and experts",
            View::SignIn => "One sign-in, or a free account, for every grown-up",
            View::Welcome => "Guardian, educator or expert: pick what brings you here",
            View::StartSession => "Who practices, what, and for how long",
            View::MyLearners => "Add learners and invite another guardian",
            View::Sharing => "Share a learner's practice with an expert",
            View::Data => "See, save, correct, pause or delete what is kept",
            View::MyClass => "Programs to practice, and families who share",
            View::StartHere => "The three things that help Blue Eel most",
            View::Questions => "What Blue Eel asks its experts",
            View::SharedLearners => "Practice that learners' guardians shared with you",
            View::Tracings => "Upload tracings for the check's scorecard",
            View::Feedback => "Every note on the letters and the practice",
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
    use crate::account::tests::holding;
    use crate::learner_session::{Page, Session};

    fn session() -> Session {
        Session {
            learner: "l1".into(),
            nickname: "Ava".into(),
            avatar: "fox".into(),
            ends_at: 10,
            shares: false,
            drawings: false,
            school: false,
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
        let open = Actor::open(&phase, Some(&holding(&[Role::Expert])));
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
        // The chip draws the fox there (components/actor_chip.rs).
        assert_eq!(learner.initial(), "A");
    }

    #[test]
    fn an_adult_with_two_roles_picks_one_and_falls_back_to_the_first() {
        let phase = Phase::Choosing {
            token: "t".into(),
            page: Page::default(),
        };
        let open = Actor::open(&phase, Some(&holding(&[Role::Admin, Role::Guardian])));
        assert_eq!(open.len(), 2);
        assert_eq!(Actor::pick(&open, None).role(), "Admin");
        assert_eq!(Actor::pick(&open, Some("Guardian")), Actor::Guardian);
        assert_eq!(Actor::pick(&open, Some("Learner")).role(), "Admin");
        let admin = Actor::pick(&open, None);
        assert_eq!(
            views(&admin)[..7],
            [
                View::AdminInbox,
                View::Experts,
                View::Usage,
                View::Flags,
                View::AgentAccess,
                View::SupportInbox,
                View::FeedbackInbox
            ]
        );
        assert_eq!(admin.first_route(), Route::AdminInbox {});
        // Then every expert view, and no practice or settings.
        assert_eq!(views(&admin)[7..], View::EXPERT);
        assert!(!views(&admin).contains(&View::Settings));
        assert_eq!(
            views(&Actor::Guardian),
            vec![
                View::MyLearners,
                View::StartSession,
                View::Sharing,
                View::Data
            ]
        );
        assert_eq!(Actor::Guardian.first_route(), Route::MyLearners {});
    }

    #[test]
    fn the_chip_offers_the_accounts_roles_not_a_button_pressed() {
        let signed_in = Phase::Choosing {
            token: "t".into(),
            page: Page::default(),
        };
        // A new account: no role yet, so the welcome page.
        let new = Actor::open(&signed_in, Some(&holding(&[])));
        assert_eq!(
            new,
            vec![Actor::Account {
                name: "ana@example.com".into()
            }]
        );
        assert!(new[0].signed_in());
        assert_eq!(new[0].first_route(), Route::Welcome {});
        assert!(views(&new[0]).contains(&View::Letter));
        // Picking guardian there opens the guardian's views for its first run.
        let mut picked = holding(&[]);
        picked.starting.push(Role::Guardian);
        assert_eq!(
            Actor::open(&signed_in, Some(&picked)),
            vec![Actor::Guardian]
        );
        // An educator's home is My class (decision 0008 item 6), with
        // practice to try a program on.
        let educator = Actor::open(&signed_in, Some(&holding(&[Role::Educator])));
        assert_eq!(educator[0].role(), "Educator");
        assert_eq!(educator[0].first_route(), Route::MyClass {});
        assert!(views(&educator[0]).contains(&View::Letter));
        // A guardian who also teaches has both.
        let both = Actor::open(
            &signed_in,
            Some(&holding(&[Role::Guardian, Role::Educator])),
        );
        assert_eq!(both.len(), 2);
        assert_eq!(Actor::pick(&both, Some("Educator")).role(), "Educator");
        // Signed in to a phase that no longer says guardian is not one.
        assert_eq!(Actor::open(&signed_in, None), vec![Actor::Guest]);
        // A guardian who turned features back on during a session.
        let unlocked = Phase::Unlocked {
            session: session(),
            token: "t".into(),
        };
        assert_eq!(Actor::open(&unlocked, None), vec![Actor::Guardian]);
    }

    #[test]
    fn a_blank_name_shows_the_role_and_every_view_has_words() {
        let expert = Actor::Expert {
            name: " ".into(),
            start_here: false,
        };
        assert_eq!(expert.name(), "Expert");
        assert_eq!(expert.initial(), "E");
        for &view in View::ALL {
            assert!(!view.name().is_empty() && !view.caption().is_empty());
        }
    }

    #[test]
    fn an_expert_sees_only_their_own_views_in_the_designs_order() {
        let expert = Actor::Expert {
            name: "Ana".into(),
            start_here: false,
        };
        assert_eq!(views(&expert), View::EXPERT);
        assert_eq!(
            View::EXPERT.map(View::name),
            [
                "Questions",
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
        assert!(!views(&expert).contains(&View::Flags));
        assert!(!views(&expert).contains(&View::AgentAccess));
        assert_eq!(expert.first_route(), Route::Questions {});
        assert_eq!(Actor::Guest.first_route(), Route::Letter {});
    }

    #[test]
    fn start_here_leads_an_experts_bar_until_they_hide_it() {
        let mut account = holding(&[Role::Expert]);
        let new = Actor::pick(&Actor::open(&Phase::Off, Some(&account)), None);
        assert_eq!(views(&new)[0], View::StartHere);
        assert_eq!(views(&new)[1..], View::EXPERT);
        assert_eq!(new.first_route(), Route::StartHere {});
        account.start_here = false;
        let hidden = Actor::pick(&Actor::open(&Phase::Off, Some(&account)), None);
        assert_eq!(views(&hidden), View::EXPERT);
        // The admin asks the questions; their bar never has it.
        let admin = Actor::pick(
            &Actor::open(&Phase::Off, Some(&holding(&[Role::Admin]))),
            None,
        );
        assert!(!views(&admin).contains(&View::StartHere));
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
