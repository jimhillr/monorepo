//! What Blue Eel's `/join` page shows before anyone signs in (sparkhill
//! decision 0008 item 8): the kind of invitation a code opens and when it
//! ends by itself, never who made it, for which learner, or an email.
//! Accepting stays [`super::wire::GuardianAction::AcceptInvite`], signed
//! in, with its own wrong-code limit; this route only reads.
//!
//! It needs no token, so a per-IP limit (`JOIN_IP_LIMITER` in
//! `wrangler.toml`, threat SPK-T20) stands before it, and it answers 503
//! while `GUARDIAN_SIGN_UP` is off, as every guardian route does.

use super::wire::{Invitation, InvitationKind, JoinAsk};
use super::{SIGN_UP_OFF, WRONG_CODE, live_code, seconds};
use crate::api::ApiResponse;
use crate::feedback::store::FeedbackDb as Db;

/// The binding for `/api/join`'s per-IP limit, in `wrangler.toml`.
pub const JOIN_LIMITER: &str = "JOIN_IP_LIMITER";

/// Codes one IP address may look up in a minute: a family opening a link
/// a few times, never a guesser's thousands (a code is one of about
/// 10^15).
pub const PER_IP_JOIN: u32 = 10;

/// What a body that isn't a [`JoinAsk`] is told.
const NOT_AN_ASK: &str = "send the code as {\"code\": \"...\"}";

/// `POST` [`super::wire::JOIN_PATH`] with `body`, at `now`, while the
/// switch is `on`.
pub async fn preview<D: Db>(db: Option<&D>, body: &str, now: u64, on: bool) -> ApiResponse {
    if !on {
        return ApiResponse::error(503, SIGN_UP_OFF);
    }
    let Ok(ask) = serde_json::from_str::<JoinAsk>(body) else {
        return ApiResponse::error(400, NOT_AN_ASK);
    };
    let Some(db) = db else {
        return super::unreadable();
    };
    match found(db, &ask.code, now).await {
        Ok(Some(invitation)) => serde_json::to_value(&invitation)
            .map_or_else(|_| super::unreadable(), |v| ApiResponse::json(200, &v)),
        Ok(None) => ApiResponse::error(404, WRONG_CODE),
        Err(refusal) => refusal,
    }
}

/// The invitation `typed` opens at `now`: a second guardian's invite, a
/// school learner's claim code (rights phase 6), or a grant's follow or
/// share link (rights phase 3).
async fn found<D: Db>(db: &D, typed: &str, now: u64) -> Result<Option<Invitation>, ApiResponse> {
    if let Some(code) = live_code(db, typed, "invite", now).await? {
        return Ok(Some(Invitation {
            kind: InvitationKind::SecondGuardian,
            expires_at: seconds(code.expires_at),
        }));
    }
    if let Some(code) = live_code(db, typed, crate::schools::CLAIM, now).await? {
        return Ok(Some(Invitation {
            kind: InvitationKind::SchoolLearner,
            expires_at: seconds(code.expires_at),
        }));
    }
    let Some(code) = super::check::typed_code(typed) else {
        return Ok(None);
    };
    let id = super::check::hash(&code);
    for (via, kind) in [
        ("follow", InvitationKind::FollowLearner),
        ("share", InvitationKind::ShareLearner),
    ] {
        if let Some(link) = crate::grants::live_request(db, &id, via, now).await? {
            return Ok(Some(Invitation {
                kind,
                expires_at: seconds(link.expires_at),
            }));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::tests::{NOW, run};
    use crate::feedback::tests::Sqlite;
    use crate::guardians::consent::{Consent, Notice};
    use crate::guardians::wire::{GuardianPage, INVITE_SECONDS};
    use crate::guardians::{Request, handle};

    const PAT: &str = "auth0|pat";
    const RANDOM: [u8; 32] = [9; 32];

    fn open() -> Consent {
        let mut consent = Consent::committed().unwrap();
        consent.reviewed = true;
        consent.countries = vec!["US".into()];
        consent
    }

    fn post(db: &Sqlite, body: &str) -> (u16, String) {
        let request = Request {
            sub: PAT,
            verified: true,
            method: "POST",
            body,
            now: NOW,
            country: Some("US"),
            random: &RANDOM,
        };
        let answer = run(handle(db, &open(), request));
        (answer.status, answer.body)
    }

    /// Pat confirms, adds Robin and makes an invite code.
    fn a_code(db: &Sqlite) -> String {
        let notice = Notice::committed().unwrap().version;
        let confirm = format!(
            r#"{{"action":"confirm_adult","role":"guardian","birth_year":1980,"notice":{notice}}}"#
        );
        assert_eq!(post(db, &confirm).0, 200);
        let (_, body) = post(
            db,
            r#"{"action":"add_learner","nickname":"Robin","avatar":"otter"}"#,
        );
        let page: GuardianPage = serde_json::from_str(&body).unwrap();
        let robin = &page.learners[0].id;
        let (status, body) = post(
            db,
            &format!(r#"{{"action":"invite_guardian","learner":"{robin}"}}"#),
        );
        assert_eq!(status, 200, "{body}");
        let page: GuardianPage = serde_json::from_str(&body).unwrap();
        page.code.unwrap().code
    }

    fn ask(code: &str) -> String {
        format!(r#"{{"code":"{code}"}}"#)
    }

    #[test]
    fn a_live_code_says_its_kind_and_end_and_nothing_else() {
        let db = Sqlite::new();
        let code = a_code(&db);
        let spaced = format!("{}-{}", &code[..5], &code[5..]).to_lowercase();
        for typed in [code.clone(), spaced] {
            let answer = run(preview(Some(&db), &ask(&typed), NOW, true));
            assert_eq!(answer.status, 200, "{}", answer.body);
            let invitation: Invitation = serde_json::from_str(&answer.body).unwrap();
            assert_eq!(invitation.kind, InvitationKind::SecondGuardian);
            assert_eq!(invitation.expires_at, NOW + INVITE_SECONDS);
            // No name, learner, picture, account or email before sign-in.
            for secret in ["Robin", "otter", PAT, "learner", "made_by", "@"] {
                assert!(!answer.body.contains(secret), "{secret}: {}", answer.body);
            }
        }
        // Looking keeps nothing and uses nothing up.
        assert_eq!(db.count("blue_eel_learner_codes"), 1);
    }

    #[test]
    fn a_wrong_used_or_expired_code_opens_nothing() {
        let db = Sqlite::new();
        let code = a_code(&db);
        let later = NOW + INVITE_SECONDS + 1;
        for (typed, now) in [
            ("AAAAAAAAAA", NOW),
            ("not a code", NOW),
            (code.as_str(), later),
        ] {
            let answer = run(preview(Some(&db), &ask(typed), now, true));
            assert_eq!(answer.status, 404, "{typed}");
            assert!(answer.body.contains("isn't right"), "{}", answer.body);
        }
        // A wrong look writes nothing: the per-IP limit holds guessers back.
        let history = db.dump("blue_eel_learner_history");
        assert!(!history.contains("invite_code_wrong"), "{history}");
    }

    #[test]
    fn off_or_unreadable_says_so() {
        let db = Sqlite::new();
        let off = run(preview(Some(&db), &ask("AAAAAAAAAA"), NOW, false));
        assert_eq!(off.status, 503);
        assert!(off.body.contains(SIGN_UP_OFF));
        let no_db = run(preview::<Sqlite>(None, &ask("AAAAAAAAAA"), NOW, true));
        assert_eq!(no_db.status, 503);
        for body in ["", "{}", r#"{"code":"x","learner":"y"}"#] {
            assert_eq!(
                run(preview(Some(&db), body, NOW, true)).status,
                400,
                "{body}"
            );
        }
    }

    /// Blue Eel's copy of the wire reads the same file
    /// (`blue_eel/src/guardian_mode/tests.rs`).
    #[test]
    fn the_join_wire_file_is_what_the_worker_reads_and_writes() {
        #[derive(serde::Deserialize)]
        struct Wire {
            ask: JoinAsk,
            invitation: Invitation,
        }
        let wire: Wire = serde_json::from_str(include_str!("../../tests/join-wire.json")).unwrap();
        assert!(crate::guardians::check::typed_code(&wire.ask.code).is_some());
        assert_eq!(wire.invitation.kind, InvitationKind::SecondGuardian);
    }

    /// Every kind this route answers has its words in the learner notice,
    /// which Blue Eel's `/join` page shows, and the notice's end matches
    /// the code's life.
    #[test]
    fn every_kind_has_its_words_in_the_notice() {
        let notice = Notice::committed().unwrap();
        for (kind, lives) in [
            (InvitationKind::SecondGuardian, INVITE_SECONDS),
            (
                InvitationKind::FollowLearner,
                crate::grants::wire::REQUEST_SECONDS,
            ),
            (
                InvitationKind::ShareLearner,
                crate::grants::wire::REQUEST_SECONDS,
            ),
            (
                InvitationKind::SchoolLearner,
                crate::schools::wire::CLAIM_SECONDS,
            ),
        ] {
            let kind = serde_json::to_value(kind).unwrap();
            let words = notice
                .invitation
                .iter()
                .find(|i| kind == i.kind.as_str())
                .unwrap_or_else(|| panic!("{kind} in learner-notice.toml"));
            assert_eq!(u64::from(words.days) * 24 * 60 * 60, lives);
            assert!(!words.shares.is_empty() && !words.never.is_empty());
        }
    }
}
