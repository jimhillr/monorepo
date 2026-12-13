//! The two guardian routes' gates, before [`super::handle`] and
//! [`super::device`]: the `GUARDIAN_SIGN_UP` switch, the token or the
//! learner key, and the database. Kept here so `api.rs` only names them.

use auth_sdk_token_check::{Rejection, User};

use super::consent::Consent;
use super::{Request, SIGN_UP_OFF};
use crate::api::{ApiResponse, Call};
use crate::feedback::store::FeedbackDb as Db;

/// What the Worker read from the request besides its body.
#[derive(Debug, Clone, Copy)]
pub struct Context<'a> {
    /// The `GUARDIAN_SIGN_UP` switch.
    pub on: bool,
    /// Cloudflare's `CF-IPCountry`.
    pub country: Option<&'a str>,
    /// 32 random bytes from `crypto.getRandomValues`.
    pub random: &'a [u8; 32],
}

/// `GET` or `POST` [`super::wire::GUARDIAN_PATH`]: a 503 while the switch
/// is off, whoever asks, then the token's rejection, then the guardian
/// page.
pub async fn answer_guardian<D: Db>(
    call: Call<'_>,
    user: Result<User, Rejection>,
    consent: Option<&Consent>,
    db: Option<&D>,
    context: Context<'_>,
) -> ApiResponse {
    if !context.on {
        return ApiResponse::error(503, SIGN_UP_OFF);
    }
    let user = match user {
        Ok(user) => user,
        Err(rejection) => return ApiResponse::refused(rejection),
    };
    let (Some(consent), Some(db)) = (consent, db) else {
        return ApiResponse::error(
            503,
            "your learners could not be read; try again in a minute",
        );
    };
    let request = Request {
        sub: &user.sub,
        verified: user.email.is_some(),
        method: call.method,
        body: call.body,
        now: call.now,
        country: context.country,
        random: context.random,
    };
    super::handle(db, consent, request).await
}

/// `GET` or `POST` [`super::wire::PAIR_PATH`] from Blue Eel: a 503 while
/// the switch is off, a 401 without a well-formed learner key.
pub async fn answer_pair<D: Db>(
    call: Call<'_>,
    key_hash: Option<&str>,
    on: bool,
    db: Option<&D>,
) -> ApiResponse {
    if !on {
        return ApiResponse::error(503, SIGN_UP_OFF);
    }
    let Some(key_hash) = key_hash else {
        return ApiResponse::error(401, "this device's learner key is missing or malformed");
    };
    let Some(db) = db else {
        return ApiResponse::error(503, "pairing could not be read; try again in a minute");
    };
    super::device(db, key_hash, call.method, call.body, call.now).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::tests::{NOW, run};
    use crate::api::Route;
    use crate::feedback::tests::Sqlite;

    const RANDOM: [u8; 32] = [5; 32];

    fn call(method: &'static str, body: &'static str) -> Call<'static> {
        Call {
            route: Route::Guardian,
            method,
            body,
            now: NOW,
        }
    }

    fn context(on: bool) -> Context<'static> {
        Context {
            on,
            country: Some("US"),
            random: &RANDOM,
        }
    }

    fn pat() -> User {
        User {
            sub: "auth0|pat".into(),
            email: Some("pat@example.com".into()),
        }
    }

    #[test]
    fn while_off_every_guardian_call_is_a_503_and_nothing_is_kept() {
        let db = Sqlite::new();
        let consent = Consent::committed().unwrap();
        let body = r#"{"action":"confirm_adult","role":"guardian","birth_year":1980,"notice":1}"#;
        for (method, body) in [("GET", ""), ("POST", body)] {
            let off = run(answer_guardian(
                call(method, body),
                Ok(pat()),
                Some(&consent),
                Some(&db),
                context(false),
            ));
            assert_eq!(off.status, 503);
            assert!(off.body.contains(SIGN_UP_OFF));
        }
        let pair = run(answer_pair(
            call("POST", "{}"),
            Some("abc"),
            false,
            Some(&db),
        ));
        assert_eq!(pair.status, 503);
        assert_eq!(db.count("blue_eel_adults"), 0);
    }

    #[test]
    fn when_on_a_token_and_a_key_are_needed() {
        let db = Sqlite::new();
        let consent = Consent::committed().unwrap();
        let refused = run(answer_guardian(
            call("GET", ""),
            Err(Rejection::Expired),
            Some(&consent),
            Some(&db),
            context(true),
        ));
        assert_eq!(refused.status, 401);
        let page = run(answer_guardian(
            call("GET", ""),
            Ok(pat()),
            Some(&consent),
            Some(&db),
            context(true),
        ));
        assert_eq!(page.status, 200, "{}", page.body);
        // The committed consent.toml opens nowhere yet.
        assert!(page.body.contains(r#""open":false"#), "{}", page.body);
        let no_db: Option<&Sqlite> = None;
        assert_eq!(
            run(answer_guardian(
                call("GET", ""),
                Ok(pat()),
                Some(&consent),
                no_db,
                context(true)
            ))
            .status,
            503
        );
        assert_eq!(
            run(answer_pair(call("GET", ""), None, true, Some(&db))).status,
            401
        );
        assert_eq!(
            run(answer_pair(call("GET", ""), Some("abc"), true, Some(&db))).status,
            404
        );
    }
}
