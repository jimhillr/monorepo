//! What the sign-in page answers when it is asked, in a hidden frame,
//! whether anyone is signed in (`web::silent`). Kept apart from the browser
//! so it is tested natively.

use std::time::Duration;

use serde::Deserialize;

use crate::provider::{AuthError, Refusal};

/// How long the frame has to answer before the person counts as signed out.
pub(crate) const TIMEOUT: Duration = Duration::from_secs(10);

/// The errors that only mean "nobody is signed in, or they would have to do
/// something first" (OpenID Connect Core 1.0, section 3.1.2.6).
const NOT_SIGNED_IN: [&str; 4] = [
    "login_required",
    "interaction_required",
    "consent_required",
    "account_selection_required",
];

/// A code to finish the sign-in with, and the `state` it came back with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Answer {
    pub(crate) code: String,
    pub(crate) state: String,
}

#[derive(Deserialize)]
struct Message {
    r#type: String,
    response: Response,
}

#[derive(Deserialize)]
struct Response {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
    error_description: Option<String>,
}

/// The answer in a message's `data`, as JSON: `None` for a message that
/// isn't one, and inside it `Ok(None)` when nobody is signed in.
pub(crate) fn parse_answer(data: &str) -> Option<Result<Option<Answer>, AuthError>> {
    let message: Message = serde_json::from_str(data).ok()?;
    if message.r#type != "authorization_response" {
        return None;
    }
    let response = message.response;
    Some(match (response.error, response.code, response.state) {
        (Some(error), _, _) if NOT_SIGNED_IN.contains(&error.as_str()) => Ok(None),
        (Some(code), _, _) => Err(AuthError::AuthorizationDenied(Refusal {
            code,
            description: response.error_description,
        })),
        (None, Some(code), Some(state)) => Ok(Some(Answer { code, state })),
        (None, None, _) => Err(AuthError::MissingUrlParameter("code".to_string())),
        (None, _, None) => Err(AuthError::MissingUrlParameter("state".to_string())),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(response: &str) -> Option<Result<Option<Answer>, AuthError>> {
        parse_answer(&format!(
            r#"{{"type":"authorization_response","response":{response}}}"#
        ))
    }

    #[test]
    fn a_code_and_state_finish_the_sign_in() {
        let expected = Answer {
            code: "c".to_string(),
            state: "s".to_string(),
        };
        assert!(
            matches!(answer(r#"{"code":"c","state":"s"}"#), Some(Ok(Some(a))) if a == expected)
        );
    }

    #[test]
    fn nobody_signed_in_is_no_error() {
        // As Auth0 wrote it on 2027-01-02.
        let live =
            r#"{"error":"login_required","error_description":"Login required","state":"abc"}"#;
        assert!(matches!(answer(live), Some(Ok(None))));
        for error in NOT_SIGNED_IN {
            assert!(matches!(
                answer(&format!(r#"{{"error":"{error}"}}"#)),
                Some(Ok(None))
            ));
        }
    }

    #[test]
    fn a_refusal_or_half_an_answer_signs_nobody_in() {
        assert!(matches!(
            answer(r#"{"error":"access_denied","code":"c","state":"s"}"#),
            Some(Err(AuthError::AuthorizationDenied(_)))
        ));
        for half in [r#"{"code":"c"}"#, r#"{"state":"s"}"#, "{}"] {
            assert!(
                matches!(answer(half), Some(Err(AuthError::MissingUrlParameter(_)))),
                "{half}"
            );
        }
    }

    #[test]
    fn other_messages_are_not_answers() {
        for other in [
            "",
            "null",
            r#""hello""#,
            r#"{"type":"relay_request"}"#,
            r#"{"type":"other","response":{"code":"c","state":"s"}}"#,
        ] {
            assert!(parse_answer(other).is_none(), "{other}");
        }
    }
}
