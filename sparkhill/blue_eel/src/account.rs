//! Who the signed-in account is (sparkhill decision 0008 item 3). There is
//! one sign-in: after it, Blue Eel asks the API Worker once, `GET /api/me`
//! with the access token, and the answer lists every role the account
//! holds and what is waiting for it. The header's chip offers exactly
//! those roles (`actor.rs`), never one picked by a button before signing
//! in. The Worker still checks every call; this only decides what the app
//! shows.
//!
//! A new account holds no role and lands on the welcome page (item 4),
//! where it picks what brings it here. A role picked there is kept in
//! [`Account::starting`] for this page load, so its views open while its
//! first run (the adult question, a request to join) is not done yet.

use crate::Route;
use crate::actor::Actor;
use crate::experts::access::Token;
use crate::experts::whats_new::wire::News;
use crate::learner_session::Phase;
use access_admin_area::Attention;
use auth_sdk_access_ui::ui::SignIn;
use auth_sdk_access_ui::wire::{HistoryLine, account as deletion};
use serde::{Deserialize, Deserializer};

/// The Worker's route, the same path as the Worker's `src/account.rs`.
pub const PATH: &str = "/api/me";

/// A role an account can hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Blue Eel's admin: appoints the experts, and has every expert view.
    Admin,
    /// A domain expert the admin appointed.
    Expert,
    /// A learner's parent or legal guardian.
    Guardian,
    /// Someone who teaches: their home is My students (decision 0008 item 6).
    Educator,
}

impl Role {
    /// The Worker's word for it; `None` for a word this build doesn't know.
    #[must_use]
    pub fn parse(word: &str) -> Option<Role> {
        match word {
            "admin" => Some(Role::Admin),
            "expert" => Some(Role::Expert),
            "guardian" => Some(Role::Guardian),
            "educator" => Some(Role::Educator),
            _ => None,
        }
    }

    /// Its name as the header's chip shows it, which is also the word kept
    /// on the device for the role picked (`actor::ROLE_KEY`). Not the
    /// Worker's word, which [`Role::parse`] reads.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Role::Admin => "Admin",
            Role::Expert => "Expert",
            Role::Guardian => "Guardian",
            Role::Educator => "Educator",
        }
    }
}

/// What is waiting for the account, as the Worker said.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Waiting {
    /// The admin only: how many people are asking to be experts.
    #[serde(default)]
    pub expert_requests: Option<usize>,
    /// The admin only: how many wait in each of their inboxes, for the
    /// **Inbox** page.
    #[serde(default, deserialize_with = "counts")]
    pub attention: Option<Attention>,
    /// The admin only: who became or stopped being an admin in the last 14
    /// days, in words.
    #[serde(default)]
    pub admin_changes: Vec<HistoryLine>,
    /// Their own request to be an expert, while it waits.
    #[serde(default)]
    pub my_expert_request: Option<u64>,
    /// An appointed expert who hasn't accepted the expert agreement: it
    /// opens before any expert page (decision 0008 item 7).
    #[serde(default)]
    pub expert_agreement: bool,
    /// With [`Self::expert_agreement`]: they accepted an older version, so
    /// the page says what changed instead of welcoming them.
    #[serde(default)]
    pub expert_agreement_changed: bool,
    /// When the admin declined their request, within the last 30 days.
    #[serde(default)]
    pub my_expert_declined: Option<u64>,
}

/// Reads the admin's counts, or none: the counts only help, so ones this
/// build can't read never keep anyone from signing in.
fn counts<'de, D: Deserializer<'de>>(from: D) -> Result<Option<Attention>, D::Error> {
    let counts = serde_json::Value::deserialize(from)?;
    Ok(serde_json::from_value(counts).ok())
}

/// The admin's counts in the Worker's answer to `GET` [`PATH`], if it holds
/// any.
#[must_use]
pub fn attention(status: i64, body: &str) -> Option<Attention> {
    if status != 200 {
        return None;
    }
    let wire: Wire = serde_json::from_str(body).ok()?;
    wire.waiting.attention
}

/// The signed-in account, and its token, kept in memory only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    /// Their Auth0 user ID, as the Worker answered it.
    pub sub: String,
    /// The email Auth0 verified, for their own chip.
    pub email: Option<String>,
    /// The roles the Worker says the account holds.
    pub roles: Vec<Role>,
    pub waiting: Waiting,
    /// Roles picked on the welcome page on this page load whose first run
    /// isn't done yet. Never sent anywhere.
    pub starting: Vec<Role>,
    /// Whether an expert's left bar has Start here: until they hide it on
    /// this device (`experts/start.rs`). Never sent anywhere.
    pub start_here: bool,
    /// What is new on an expert's Questions and Feedback, once the Worker
    /// said (`experts/whats_new.rs`).
    pub news: Option<News>,
    pub token: Token,
    /// The ID token of the same sign-in, for Delete my account only.
    pub id_token: Option<Token>,
    /// The persona this account has on (`auth_sdk` decision 0007 item 5),
    /// while one is: every page shows its banner.
    pub persona: Option<Persona>,
    /// Whether the account may use personas (the admin and testers): the
    /// account menu offers the switcher and the left bar the Personas page.
    pub personas: bool,
    /// Whether the admin turned the `runway_bar` flag on for this account
    /// (`health.rs`).
    pub runway_bar: bool,
    /// Whether the `seasonal_touches` flag is on for this account
    /// (`seasonal.rs`).
    pub seasonal_touches: bool,
}

/// A persona the account has on, as `/api/me` says.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Persona {
    /// Such as `learner`.
    pub key: String,
    /// What the banner calls it, such as "Learner".
    pub name: String,
    /// When it ends by itself, in seconds since the Unix epoch.
    pub expires_at: u64,
}

/// The learner persona: Blue Eel opens its timed session.
pub const LEARNER_PERSONA: &str = "learner";

/// The JSON `GET` [`PATH`] answers.
#[derive(Deserialize)]
struct Wire {
    sub: String,
    #[serde(default)]
    email: Option<String>,
    roles: Vec<String>,
    #[serde(default)]
    waiting: Waiting,
    #[serde(default)]
    persona: Option<Persona>,
    #[serde(default)]
    personas: bool,
    #[serde(default)]
    runway_bar: bool,
    #[serde(default)]
    seasonal_touches: bool,
}

/// The status of every signed-in call of an account its owner deleted: the
/// app then offers only Keep my account (risk decision 0004).
pub const CLOSED: i64 = 403;

/// A sign-in as `auth_sdk`'s Delete my account screens take it.
#[must_use]
pub fn deletion_sign_in(access_token: String, id_token: Option<String>) -> SignIn {
    SignIn {
        url: format!("{}{}", crate::share::API_ORIGIN, deletion::PATH),
        access_token,
        id_token,
    }
}

/// What the app says when it couldn't read the account.
pub const UNREADABLE: &str =
    "Blue Eel couldn't read your account. Check the connection and sign in again.";

/// What it says when the server refused a token it had just been given.
pub const REFUSED: &str = "Blue Eel's server didn't accept this sign-in. Sign in again, and tell Jim if it happens twice.";

impl Account {
    /// What the Worker's `status` and `body` mean, for the account whose
    /// access token is `token`.
    ///
    /// # Errors
    ///
    /// A sentence for the person when the answer isn't an account.
    pub fn from_answer(status: i64, body: &str, token: String) -> Result<Account, String> {
        match status {
            200 => {
                let wire: Wire = serde_json::from_str(body).map_err(|_| UNREADABLE.to_owned())?;
                if wire.sub.is_empty() {
                    return Err(UNREADABLE.to_owned());
                }
                Ok(Account {
                    sub: wire.sub,
                    email: wire.email.filter(|e| !e.trim().is_empty()),
                    roles: wire.roles.iter().filter_map(|r| Role::parse(r)).collect(),
                    waiting: wire.waiting,
                    starting: Vec::new(),
                    start_here: true,
                    news: None,
                    token: Token(token),
                    id_token: None,
                    persona: wire.persona,
                    personas: wire.personas,
                    runway_bar: wire.runway_bar,
                    seasonal_touches: wire.seasonal_touches,
                })
            }
            401 => Err(REFUSED.to_owned()),
            _ => Err(UNREADABLE.to_owned()),
        }
    }

    /// This sign-in, for the account service's calls.
    #[must_use]
    pub fn sign_in(&self) -> SignIn {
        let id_token = self.id_token.clone().map(|t| t.0);
        deletion_sign_in(self.token.0.clone(), id_token)
    }

    /// Whether the Worker says the account holds `role`.
    #[must_use]
    pub fn holds(&self, role: Role) -> bool {
        self.roles.contains(&role)
    }

    /// Whether the chip offers `role`: held, or picked on the welcome page.
    #[must_use]
    pub fn offers(&self, role: Role) -> bool {
        self.holds(role) || self.starting.contains(&role)
    }

    /// What the chip calls them: their verified email, or nothing (the chip
    /// then shows the role's word).
    #[must_use]
    pub fn name(&self) -> String {
        self.email.clone().unwrap_or_default()
    }

    /// Where a sign-in with no page to go back to lands (decision 0008
    /// item 9): the home of the role picked on this device (`chosen`, from
    /// the chip) if the account still holds it, or of its first role; for
    /// an account with no role yet, the request page while one waits or
    /// says "Not this time" (item 7), and otherwise the welcome page.
    #[must_use]
    pub fn home(&self, chosen: Option<&str>) -> Route {
        let open = Actor::open(&Phase::Off, Some(self));
        match Actor::pick(&open, chosen) {
            Actor::Account { .. }
                if self.waiting.my_expert_request.is_some()
                    || self.waiting.my_expert_declined.is_some() =>
            {
                Route::Experts {}
            }
            actor => actor.first_route(),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// An account holding `roles`, for the tests.
    pub fn holding(roles: &[Role]) -> Account {
        Account {
            sub: "auth0|1".into(),
            email: Some("ana@example.com".into()),
            roles: roles.to_vec(),
            waiting: Waiting::default(),
            starting: Vec::new(),
            start_here: true,
            news: None,
            token: Token("t".into()),
            id_token: None,
            persona: None,
            personas: false,
            runway_bar: false,
            seasonal_touches: false,
        }
    }

    fn parse(body: &str) -> Result<Account, String> {
        Account::from_answer(200, body, "t".into())
    }

    #[test]
    fn the_worker_names_every_role_and_what_waits() {
        let account = parse(
            r#"{"sub":"auth0|1","email":"ana@example.com","roles":["admin","guardian"],"waiting":{"expert_requests":2,"admin_changes":[{"id":1,"at":5,"text":"Ana became an admin."}]}}"#,
        )
        .unwrap();
        assert_eq!(
            account.waiting.admin_changes[0].text,
            "Ana became an admin."
        );
        assert_eq!(account.roles, vec![Role::Admin, Role::Guardian]);
        assert_eq!(account.waiting.expert_requests, Some(2));
        assert_eq!(account.name(), "ana@example.com");
        assert_eq!(account.home(None), Route::AdminInbox {});
        // The role last picked on this device wins while the account holds it.
        assert_eq!(account.home(Some("Guardian")), Route::MyLearners {});
        assert_eq!(account.home(Some("Expert")), Route::AdminInbox {});
    }

    #[test]
    fn the_admins_counts_are_read_and_ones_it_cant_read_never_stop_a_sign_in() {
        let body =
            r#"{"sub":"auth0|1","roles":["admin"],"waiting":{"attention":{"access":{"open":2}}}}"#;
        let counts = attention(200, body).unwrap();
        assert_eq!(counts.needs(), ["2 access requests"]);
        assert_eq!(attention(503, body), None);
        let later = parse(
            r#"{"sub":"auth0|1","roles":["admin"],"waiting":{"attention":{"sponsors":{"open":2}}}}"#,
        )
        .unwrap();
        assert_eq!(later.waiting.attention, None);
        assert!(later.holds(Role::Admin));
    }

    #[test]
    fn the_worker_names_the_persona_on_and_who_may_use_one() {
        let plain = parse(r#"{"sub":"auth0|1","roles":["admin"]}"#).unwrap();
        assert_eq!(plain.persona, None);
        assert!(!plain.personas);
        let acting = parse(
            r#"{"sub":"sample|ab","roles":["guardian"],"personas":true,"persona":{"key":"learner","name":"Learner","expires_at":1700000000}}"#,
        )
        .unwrap();
        assert!(acting.personas);
        assert_eq!(
            acting.persona,
            Some(Persona {
                key: LEARNER_PERSONA.into(),
                name: "Learner".into(),
                expires_at: 1_700_000_000,
            })
        );
    }

    #[test]
    fn a_new_account_lands_on_welcome_and_a_waiting_request_on_its_page() {
        let new = parse(r#"{"sub":"auth0|1","roles":[],"waiting":{}}"#).unwrap();
        assert_eq!(new.home(None), Route::Welcome {});
        assert_eq!(new.name(), "");
        let asked =
            parse(r#"{"sub":"auth0|1","roles":[],"waiting":{"my_expert_request":5}}"#).unwrap();
        assert_eq!(asked.home(None), Route::Experts {});
        // "Not this time" opens at their next sign-in too (item 7).
        let declined =
            parse(r#"{"sub":"auth0|1","roles":[],"waiting":{"my_expert_declined":5}}"#).unwrap();
        assert_eq!(declined.home(None), Route::Experts {});
        let agreement =
            parse(r#"{"sub":"auth0|1","roles":["expert"],"waiting":{"expert_agreement":true}}"#)
                .unwrap();
        assert!(agreement.waiting.expert_agreement);
        // An educator lands on My students (decision 0008 item 9).
        let educator = parse(r#"{"sub":"auth0|1","roles":["educator"],"waiting":{}}"#).unwrap();
        assert_eq!(educator.home(None), Route::MyStudents {});
    }

    #[test]
    fn each_role_lands_on_its_home() {
        let mut expert = holding(&[Role::Expert]);
        assert_eq!(expert.home(None), Route::StartHere {});
        // Hidden, the questions are first.
        expert.start_here = false;
        assert_eq!(expert.home(None), Route::Questions {});
        assert_eq!(holding(&[Role::Guardian]).home(None), Route::MyLearners {});
        let mut picked = holding(&[]);
        picked.starting.push(Role::Guardian);
        assert!(picked.offers(Role::Guardian) && !picked.holds(Role::Guardian));
        assert_eq!(picked.home(None), Route::MyLearners {});
    }

    #[test]
    fn unknown_roles_are_skipped_and_anything_else_is_not_an_account() {
        let later = parse(r#"{"sub":"auth0|1","roles":["teacher_of_the_year","expert"]}"#).unwrap();
        assert_eq!(later.roles, vec![Role::Expert]);
        for (status, body) in [
            (200, "not json"),
            (200, r#"{"sub":"","roles":[]}"#),
            (200, r#"{"roles":["admin"]}"#),
            (503, r#"{"error":"your account could not be read"}"#),
            (-1, ""),
        ] {
            assert_eq!(
                Account::from_answer(status, body, "t".into()),
                Err(UNREADABLE.to_owned()),
                "{status} {body}"
            );
        }
        assert_eq!(
            Account::from_answer(401, "", "t".into()),
            Err(REFUSED.to_owned())
        );
    }

    #[test]
    fn the_token_never_shows_in_debug_output() {
        assert!(!format!("{:?}", holding(&[])).contains("\"t\""));
    }
}
