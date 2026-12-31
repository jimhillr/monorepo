//! `GET` or `POST /api/me`: Blue Eel's one answer to "who is this account"
//! (sparkhill decision 0008 item 3). After the one sign-in, Blue Eel asks
//! this once and builds the header's chip from it: every role the account
//! holds and what is waiting for it, never from which button was pressed.
//!
//! The roles come from where Blue Eel already keeps them:
//!
//! - **admin** and **expert** from Blue Eel's access schema ([`crate::access`]):
//!   the admin may `appoint`, an appointed domain expert may `tune`. The
//!   admin's role includes the expert's views, so an admin is listed as
//!   `admin` only.
//! - **guardian** and **educator** from the adult question
//!   ([`crate::guardians`], decision 0006 item 2): what the adult
//!   confirmed. Someone who answered as a child holds neither, ever.
//!
//! What is waiting: for the admin, how many people ask to be experts and
//! how many wait in each inbox ([`crate::attention`]); for an expert, the expert agreement until they accept it ([`crate::asks`]);
//! for anyone else, their own request to be one while it waits; for a
//! guardian, how many requests to share a learner wait for them (rights
//! phase 3).
//!
//! Every signed-in account gets a 200, with no roles for a new one, so
//! Blue Eel can open the welcome page (item 4). It never carries a
//! learner, and the email only as Auth0 verified it, for the person's own
//! chip.

use access_admin_area::Attention;
use auth_sdk_access_ui::server;
use auth_sdk_access_ui::wire::HistoryLine;
use auth_sdk_authz::access::{Access, AccessStore};
use auth_sdk_token_check::User;
use product_db::{Op, Update};
use serde::{Deserialize, Serialize};

use crate::access::permissions;
use crate::api::ApiResponse;
use crate::closing::tables::APPOINTMENTS;
use crate::feedback::store::FeedbackDb as Db;
use crate::guardians::adult_of;

/// The route's path, shared with Blue Eel's `src/account.rs`.
pub const PATH: &str = "/api/me";

/// The longest token `POST` [`PATH`] reads; Auth0's are about 1 KB.
pub const TOKEN_MAX: usize = 8 * 1024;

/// The `Authorization` header a `POST` [`PATH`] stands for: its body is the
/// token alone, sent as plain text, so a browser needn't ask permission
/// first (PERF-304). Every check on it is the header's.
#[must_use]
pub fn authorization(body: &str) -> Option<String> {
    let token = body.trim();
    (!token.is_empty() && token.len() <= TOKEN_MAX).then(|| format!("Bearer {token}"))
}

/// What the 503 says when either half can't be read: a partial answer
/// would show someone fewer roles than they hold.
pub const UNREADABLE: &str = "your account could not be read; try again in a minute";

/// A role an account holds, in the order the chip offers them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Blue Eel's admin: appoints the experts, and has every expert view.
    Admin,
    /// A domain expert the admin appointed.
    Expert,
    /// A learner's parent or legal guardian, by the adult question.
    Guardian,
    /// Someone who teaches, by the adult question. Blue Eel has no
    /// educator pages yet (the educators to-do); the answer says so anyway.
    Educator,
}

/// What is waiting for the account.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waiting {
    /// The admin only: how many people are asking to be experts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expert_requests: Option<usize>,
    /// The admin only: how many wait in each of their inboxes, for the
    /// **Inbox** page and pane alike ([`crate::attention`]). Left out when
    /// it can't be counted, so the page lists the inboxes without numbers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attention: Option<Attention>,
    /// The admin only: who became or stopped being an admin in the last 14
    /// days, in words, so nobody is made one quietly (`auth_sdk` decision
    /// 0006 item 2).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub admin_changes: Vec<HistoryLine>,
    /// Their own request to be an expert, while it waits: when they asked
    /// (seconds since the Unix epoch).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub my_expert_request: Option<u64>,
    /// An appointed expert who hasn't accepted the expert agreement as it is:
    /// Blue Eel shows it before anything else (decision 0008 item 7).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub expert_agreement: bool,
    /// With [`Self::expert_agreement`]: they accepted an older version, so
    /// Blue Eel says what changed instead of welcoming them.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub expert_agreement_changed: bool,
    /// When the admin declined their request to be an expert, within the
    /// last 30 days, so their sign-in opens the page that says so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub my_expert_declined: Option<u64>,
    /// A guardian only: how many requests to share one of their learners
    /// wait for an answer (rights phase 3, decision 0008 item 9), so My
    /// learners and the chip show them first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grant_requests: Option<usize>,
}

/// The answer to `GET` or `POST` [`PATH`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    /// Their Auth0 user ID, so the app can tell the answer is about the
    /// token it sent.
    pub sub: String,
    /// The email Auth0 verified, from the token, for their own chip.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    pub roles: Vec<Role>,
    pub waiting: Waiting,
}

/// `GET` [`PATH`] for a signed-in `user`, with Blue Eel's access and
/// database.
pub async fn answer<S: AccessStore, D: Db>(
    user: &User,
    access: &Access<S>,
    db: Option<&D>,
    now: u64,
) -> ApiResponse {
    let Some(db) = db else {
        return ApiResponse::error(503, UNREADABLE);
    };
    // Keeps an appointee's row on their current verified email, so the
    // Experts page names them as they sign in now. A store error only
    // leaves the old email.
    if let Some(email) = &user.email {
        refresh_email(access, db, &user.sub, email).await;
    }
    let Ok(adult) = adult_of(db, &user.sub).await else {
        return ApiResponse::error(503, UNREADABLE);
    };
    let can = permissions(access, &user.sub).await;
    let mut roles = Vec::new();
    let mut waiting = Waiting::default();
    if can.appoint {
        roles.push(Role::Admin);
        waiting.expert_requests = server::waiting(access, &user.sub, now).await;
        waiting.attention = crate::attention::read(access, db, now).await.ok();
        waiting.admin_changes = server::admin_changes(access, &user.sub, now).await;
    } else if can.tune {
        roles.push(Role::Expert);
        let Ok(agreed) = crate::asks::agreed(access, db, &user.sub).await else {
            return ApiResponse::error(503, UNREADABLE);
        };
        waiting.expert_agreement = !agreed;
        if !agreed {
            let Ok(before) = crate::asks::agreed_before(db, &user.sub).await else {
                return ApiResponse::error(503, UNREADABLE);
            };
            waiting.expert_agreement_changed = before;
        }
    } else {
        waiting.my_expert_request = access.my_request(&user.sub, now).await.ok().flatten();
        if waiting.my_expert_request.is_none() {
            let Ok(declined) = crate::asks::declined(db, &user.sub, now).await else {
                return ApiResponse::error(503, UNREADABLE);
            };
            waiting.my_expert_declined = declined;
        }
    }
    if let Some(adult) = adult.filter(|a| a.blocked == 0) {
        // Every sign-in asks this route, so it keeps the email their notices
        // go to current, and it keeps their account from being deleted as one
        // nobody opens. A persona's sample account isn't one.
        if !crate::persona::is_sample_sub(&user.sub)
            && crate::retention::signed_in(db, &user.sub, user.email.as_deref(), now)
                .await
                .is_err()
        {
            return ApiResponse::error(503, UNREADABLE);
        }
        if adult.guardian != 0 {
            roles.push(Role::Guardian);
            let Ok(n) = crate::grants::waiting_for(db, &user.sub, now).await else {
                return ApiResponse::error(503, UNREADABLE);
            };
            waiting.grant_requests = (n > 0).then_some(n);
        }
        if adult.educator != 0 {
            roles.push(Role::Educator);
        }
    }
    let account = Account {
        sub: user.sub.clone(),
        email: user.email.clone(),
        roles,
        waiting,
    };
    ApiResponse::json(200, &serde_json::json!(account))
}

/// Writes `email` on `sub`'s appointment when it holds another. Blue Eel's
/// own, since only Blue Eel still keeps emails there: it goes with them
/// (`sparkhill/issues/blue-eel-emails-2-stop.md`).
async fn refresh_email<S: AccessStore, D: Db>(access: &Access<S>, db: &D, sub: &str, email: &str) {
    let Ok(Some(row)) = access.store().appointment(sub).await else {
        return;
    };
    // The first admin's row never held one, and doesn't start to.
    if row
        .email
        .is_none_or(|kept| kept.is_empty() || kept == email)
    {
        return;
    }
    let refresh = Update::rows(&APPOINTMENTS)
        .set("email", email)
        .filter("sub", Op::Eq, sub);
    let _ = db.write(&[refresh.into()]).await;
}

#[cfg(test)]
mod tests {
    use auth_sdk_authz::access::MemoryStore;

    use super::*;
    use crate::access::load;
    use crate::access::tests::{ADMIN, NOW, run, with_expert};
    use crate::feedback::tests::Sqlite;
    use crate::guardians::consent::{Consent, Notice};
    use crate::guardians::{Request, handle};

    #[test]
    fn a_posted_token_stands_for_the_header_and_nothing_else_does() {
        assert_eq!(authorization("a.b.c\n").as_deref(), Some("Bearer a.b.c"));
        assert_eq!(authorization(" "), None);
        assert_eq!(authorization(&"a".repeat(TOKEN_MAX + 1)), None);
    }

    fn user(sub: &str) -> User {
        User {
            sub: sub.into(),
            email: Some(format!("{}@example.com", &sub[6..])),
        }
    }

    fn account(sub: &str, access: &Access<MemoryStore>, db: &Sqlite) -> Account {
        let answer = run(answer(&user(sub), access, Some(db), NOW));
        assert_eq!(answer.status, 200, "{}", answer.body);
        serde_json::from_str(&answer.body).unwrap()
    }

    /// Answers the adult question as `role`, born in `year`.
    fn confirm(db: &Sqlite, sub: &str, role: &str, year: u16) {
        let mut consent = Consent::committed().unwrap();
        consent.reviewed = true;
        consent.countries = vec!["US".into()];
        let body = format!(
            r#"{{"action":"confirm_adult","role":"{role}","birth_year":{year},"notice":{}}}"#,
            Notice::committed().unwrap().version
        );
        let answer = run(handle(
            db,
            db,
            &consent,
            Request {
                sub,
                verified: true,
                method: "POST",
                body: &body,
                now: NOW,
                country: Some("US"),
                random: &[3; 32],
            },
        ));
        assert!(
            answer.status == 200 || answer.status == 403,
            "{}",
            answer.body
        );
    }

    #[test]
    fn a_new_account_holds_no_role_and_nothing_waits() {
        let access = load(ADMIN, MemoryStore::with_emails()).unwrap();
        let db = Sqlite::new();
        let pat = account("auth0|pat", &access, &db);
        assert_eq!(pat.roles, Vec::<Role>::new());
        assert_eq!(pat.waiting, Waiting::default());
        assert_eq!(pat.email.as_deref(), Some("pat@example.com"));
        let raw = run(answer(&user("auth0|pat"), &access, Some(&db), NOW)).body;
        assert_eq!(
            raw,
            r#"{"email":"pat@example.com","roles":[],"sub":"auth0|pat","waiting":{}}"#
        );
    }

    #[test]
    fn the_admin_is_listed_once_and_sees_who_is_waiting() {
        let access = load(ADMIN, MemoryStore::with_emails()).unwrap();
        run(access.ask("auth0|pat", "", "pat@example.com", NOW)).unwrap();
        let db = Sqlite::new();
        let owner = account("auth0|owner", &access, &db);
        assert_eq!(owner.roles, vec![Role::Admin]);
        assert_eq!(owner.waiting.expert_requests, Some(1));
        let counts = owner.waiting.attention.unwrap();
        assert_eq!(counts.needs(), ["1 access request"]);
        // Pat's own request is waiting for them.
        let pat = account("auth0|pat", &access, &db);
        assert_eq!(pat.roles, Vec::<Role>::new());
        assert_eq!(pat.waiting.my_expert_request, Some(NOW));
        assert_eq!(pat.waiting.attention, None);
    }

    #[test]
    fn one_account_holds_every_role_it_has() {
        let access = with_expert();
        let db = Sqlite::new();
        confirm(&db, "auth0|expert", "guardian", 1980);
        let ana = account("auth0|expert", &access, &db);
        assert_eq!(ana.roles, vec![Role::Expert, Role::Guardian]);
        // Appointed, but the expert agreement still waits for them.
        assert!(ana.waiting.expert_agreement);
        confirm(&db, "auth0|teach", "educator", 1975);
        assert_eq!(
            account("auth0|teach", &access, &db).roles,
            vec![Role::Educator]
        );
    }

    #[test]
    fn somebody_warned_is_not_told_all_is_well_when_their_visit_is_not_kept() {
        let access = load(ADMIN, MemoryStore::with_emails()).unwrap();
        let db = Sqlite::new();
        confirm(&db, "auth0|pat", "guardian", 1980);
        db.batch(
            "INSERT INTO blue_eel_adult_seen (sub, email, seen_at, opened_at, warned_at)
               VALUES ('auth0|pat', 'pat@example.com', 5, 5, 6);
             CREATE TRIGGER full BEFORE UPDATE ON blue_eel_adult_seen
             BEGIN SELECT RAISE(ABORT, 'full'); END;",
        );
        let me = || run(answer(&user("auth0|pat"), &access, Some(&db), NOW)).status;
        assert_eq!(me(), 503);
        db.batch("DROP TRIGGER full");
        assert_eq!(me(), 200);
        let kept = "SELECT opened_at FROM blue_eel_adult_seen WHERE warned_at = 0";
        assert_eq!(db.query_i64(kept), i64::try_from(NOW).unwrap());
    }

    #[test]
    fn every_sign_in_keeps_the_email_current_whatever_it_opens() {
        let access = load(ADMIN, MemoryStore::with_emails()).unwrap();
        let db = Sqlite::new();
        let (pat, sample) = ("auth0|pat", crate::persona::sample_sub("auth0|pat"));
        for sub in [pat, sample.as_str()] {
            confirm(&db, sub, "guardian", 1980);
            db.batch(&format!(
                "INSERT INTO blue_eel_adult_seen (sub, email, seen_at)
                 VALUES ('{sub}', 'old@example.com', 5)"
            ));
        }
        let kept = |sub: &str, column: &str| {
            db.query_i64(&format!(
                "SELECT {column} FROM blue_eel_adult_seen WHERE sub = '{sub}'"
            ))
        };
        // Pat never opens My learners: this is the only call.
        account(pat, &access, &db);
        assert_eq!(kept(pat, "seen_at"), i64::try_from(NOW).unwrap());
        assert!(db.dump("blue_eel_adult_seen").contains("pat@example.com"));
        // A tester's persona is nobody's sign-in.
        account(&sample, &access, &db);
        assert_eq!(kept(&sample, "seen_at"), 5);
        // Someone with no adult role leaves nothing behind.
        account("auth0|new", &access, &db);
        assert_eq!(db.count("blue_eel_adult_seen"), 2);
    }

    #[test]
    fn an_experts_row_follows_their_verified_email() {
        let access = with_expert();
        let db = Sqlite::new();
        let row = |email: &str| {
            db.batch(&format!(
                "INSERT OR REPLACE INTO blue_eel_appointments
                 (sub, relation, email, appointed_by, appointed_at)
                 VALUES ('auth0|expert', 'domain_expert', '{email}', 'x', 1)"
            ));
        };
        row("old@example.com");
        account("auth0|expert", &access, &db);
        let kept = db.dump("blue_eel_appointments");
        assert!(kept.contains("expert@example.com"), "{kept}");
        // Someone with no row gets none.
        account("auth0|pat", &access, &db);
        assert_eq!(db.count("blue_eel_appointments"), 1);
    }

    #[test]
    fn someone_who_answered_as_a_child_holds_no_adult_role() {
        let access = load(ADMIN, MemoryStore::with_emails()).unwrap();
        let db = Sqlite::new();
        confirm(&db, "auth0|kid", "guardian", 2016);
        assert_eq!(account("auth0|kid", &access, &db).roles, Vec::<Role>::new());
    }

    #[test]
    fn without_the_database_it_is_a_503_not_fewer_roles() {
        let access = with_expert();
        let none: Option<&Sqlite> = None;
        let answer = run(answer(&user("auth0|expert"), &access, none, NOW));
        assert_eq!(answer.status, 503);
        assert!(answer.body.contains(UNREADABLE));
    }

    #[test]
    fn roles_read_as_the_app_reads_them() {
        assert_eq!(
            serde_json::to_string(&[Role::Admin, Role::Expert, Role::Guardian, Role::Educator])
                .unwrap(),
            r#"["admin","expert","guardian","educator"]"#
        );
    }
}
