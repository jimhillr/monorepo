//! The learner session route's gates, before [`super::handle`]: the
//! `GUARDIAN_SIGN_UP` switch, the token and the database. The Worker adds
//! the CORS headers for Blue Eel's origin (`LEARNER_ORIGINS`).

use auth_sdk_token_check::{Rejection, User};

use super::Request;
use crate::api::{ApiResponse, Call};
use crate::feedback::store::FeedbackDb as Db;
use crate::guardians::SIGN_UP_OFF;

/// `GET` or `POST` [`super::wire::SESSION_PATH`]: a 503 while the switch
/// is off, whoever asks, then the token's rejection, then the session.
/// `sharing` is `LEARNER_SHARING`: only while it is on is a learner's
/// practice kept for the grants on them. `teaching` is whether sharing is on
/// for the caller, by that switch or their flag: only then may an educator
/// start a session for a learner shared with them.
pub async fn answer_session<D: Db>(
    call: Call<'_>,
    user: Result<User, Rejection>,
    db: Option<&D>,
    on: bool,
    sharing: bool,
    teaching: bool,
) -> ApiResponse {
    if !on {
        return ApiResponse::error(503, SIGN_UP_OFF);
    }
    let user = match user {
        Ok(user) => user,
        Err(rejection) => return ApiResponse::refused(rejection),
    };
    let Some(db) = db else {
        return ApiResponse::error(
            503,
            "your learners could not be read; try again in a minute",
        );
    };
    let request = Request {
        sub: &user.sub,
        verified: user.email.is_some(),
        sharing,
        teaching,
        method: call.method,
        body: call.body,
        now: call.now,
    };
    super::handle(db, request).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::tests::{NOW, run};
    use crate::api::Route;
    use crate::feedback::tests::Sqlite;

    fn call(method: &'static str, body: &'static str) -> Call<'static> {
        Call {
            route: Route::LearnerSession,
            method,
            body,
            now: NOW,
        }
    }

    fn pat() -> User {
        User {
            sub: "auth0|pat".into(),
            email: Some("pat@example.com".into()),
        }
    }

    #[test]
    fn while_off_every_session_call_is_a_503_and_nothing_is_kept() {
        let db = Sqlite::new();
        let start = r#"{"action":"start","learner":"x","minutes":15}"#;
        for (method, body) in [("GET", ""), ("POST", start)] {
            let off = run(answer_session(
                call(method, body),
                Ok(pat()),
                Some(&db),
                false,
                true,
                false,
            ));
            assert_eq!(off.status, 503);
            assert!(off.body.contains(SIGN_UP_OFF));
        }
        assert_eq!(db.count("blue_eel_learner_history"), 0);
    }

    #[test]
    fn when_on_a_token_and_a_database_are_needed() {
        let db = Sqlite::new();
        let refused = run(answer_session(
            call("GET", ""),
            Err(Rejection::Expired),
            Some(&db),
            true,
            true,
            false,
        ));
        assert_eq!(refused.status, 401);
        let no_db: Option<&Sqlite> = None;
        assert_eq!(
            run(answer_session(
                call("GET", ""),
                Ok(pat()),
                no_db,
                true,
                true,
                false,
            ))
            .status,
            503
        );
        // Signed in, but not a guardian yet: an empty picker to add
        // learners from, and no session to start.
        let not_yet = run(answer_session(
            call("GET", ""),
            Ok(pat()),
            Some(&db),
            true,
            true,
            false,
        ));
        assert_eq!(not_yet.status, 200, "{}", not_yet.body);
        assert!(not_yet.body.contains(r#""learners":[]"#));
    }
}
