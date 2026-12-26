//! `/api/personas` (`auth_sdk_access_ui::wire::flags::PERSONAS_PATH`): the
//! Personas page and the account menu's switcher, for the admin and
//! testers, always about their own account. On top of
//! `auth_sdk_access_ui::server::handle_personas`, Blue Eel:
//!
//! - refuses to start a persona while the account runs a real learner
//!   session (sparkhill decision 0006 item 4: switching is unavailable
//!   inside one), [`IN_A_SESSION`];
//! - loads the sample family each time one starts ([`super::sample::load`]),
//!   and turns the persona off again if it can't, [`NOT_LOADED`];
//! - ends the learner persona's session on Stop ([`super::sample::unload`]).
//!
//! And [`me`] adds the persona, and whether the account may use personas,
//! to `GET /api/me`.

use auth_sdk_access_ui::server;
use auth_sdk_access_ui::wire::flags::PersonaAction;
use auth_sdk_authz::access::{Access, AccessStore};
use auth_sdk_authz::flags::{FlagService, FlagStore};

use super::{Acting, Scoped, sample, sample_sub};
use crate::api::ApiResponse;
use crate::feedback::store::FeedbackDb as Db;
use crate::guardians::learner_ids;
use crate::sessions::live;

/// What starting a persona says inside a real learner session.
pub const IN_A_SESSION: &str =
    "a learner session is running on this account: end it before you turn a persona on";

/// What it says when the sample family couldn't be written.
pub const NOT_LOADED: &str =
    "the sample family couldn't be set up, so the persona is off; try again in a minute";

/// One call to `/api/personas` by `sub` (the token's own account), with
/// Blue Eel's database.
pub async fn answer<A: AccessStore, F: FlagStore, D: Db>(
    access: &Access<A>,
    flags: &FlagService<F>,
    db: Option<&D>,
    sub: &str,
    method: &str,
    body: &str,
    now: u64,
) -> ApiResponse {
    let action = (method == "POST")
        .then(|| serde_json::from_str::<PersonaAction>(body).ok())
        .flatten();
    // Everyone else, a GET and a body that isn't an action get the shared
    // answer as they are: a 403, the page, or a 400.
    let (Some(action), true) = (action, access.may_use_personas(sub).await) else {
        return server::handle_personas(access, flags, sub, method, body, now)
            .await
            .into();
    };
    let Some(db) = db else {
        return ApiResponse::error(503, NOT_LOADED);
    };
    let sample_db = Scoped::new(db, true);
    let sample_account = sample_sub(sub);
    match &action {
        PersonaAction::Start { persona } => {
            match in_a_session(&Scoped::new(db, false), sub, now).await {
                Ok(false) => {}
                Ok(true) => return ApiResponse::error(409, IN_A_SESSION),
                Err(refusal) => return refusal,
            }
            let started: ApiResponse =
                server::handle_personas(access, flags, sub, method, body, now)
                    .await
                    .into();
            let wants_family = flags
                .personas()
                .get(persona)
                .is_some_and(|p| p.sample.as_deref() == Some(super::SAMPLE_FAMILY));
            if started.status != 200 || !wants_family {
                return started;
            }
            if sample::load(&sample_db, &sample_account, persona, now)
                .await
                .is_err()
            {
                let _ = flags.stop_persona(sub, now).await;
                return ApiResponse::error(503, NOT_LOADED);
            }
            started
        }
        PersonaAction::Stop => {
            // Best effort: the next start ends it too, and only the
            // tester's own sample account can reach it.
            let _ = sample::unload(&sample_db, &sample_account, now).await;
            server::handle_personas(access, flags, sub, method, body, now)
                .await
                .into()
        }
    }
}

/// Whether `sub` runs a real learner session now (`db` pinned to real rows).
async fn in_a_session<D: Db>(db: &D, sub: &str, now: u64) -> Result<bool, ApiResponse> {
    let unreadable = || crate::guardians::unreadable();
    for learner in learner_ids(db, sub).await.map_err(|_| unreadable())? {
        if live(db, sub, &learner, now)
            .await
            .map_err(|_| unreadable())?
            .is_some()
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `GET /api/me`'s answer with the persona (`persona`: its key, name and
/// end, while one is on) and whether the account may use personas
/// (`personas`), for the banner and the account menu's switcher, and
/// whether they preview the runway bar (`runway_bar`) and see the seasonal
/// touch (`seasonal_touches`). Any other answer is passed on as it is.
#[must_use]
pub fn me(answer: ApiResponse, acting: &Acting, may_use_personas: bool) -> ApiResponse {
    if answer.status != 200 {
        return answer;
    }
    let Ok(mut body) = serde_json::from_str::<serde_json::Value>(&answer.body) else {
        return answer;
    };
    let Some(object) = body.as_object_mut() else {
        return answer;
    };
    if let Some(persona) = &acting.persona {
        object.insert(
            "persona".to_owned(),
            serde_json::json!({
                "key": persona.key,
                "name": persona.name,
                "expires_at": persona.expires_at,
            }),
        );
    }
    for (key, on) in [
        (crate::flags::RUNWAY_BAR, acting.runway_bar),
        (crate::flags::SEASONAL_TOUCHES, acting.seasonal_touches),
    ] {
        if on {
            object.insert(key.to_owned(), serde_json::Value::Bool(true));
        }
    }
    if may_use_personas {
        object.insert("personas".to_owned(), serde_json::Value::Bool(true));
    }
    ApiResponse::json(200, &body)
}
