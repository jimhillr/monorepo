//! The Worker's half of the Flags and Personas pages
//! ([decision 0007](../../../docs/decisions/0007-per-user-flags-and-personas.md)
//! items 1 and 5), on `auth_sdk_authz::flags::FlagService`:
//!
//! ```ignore
//! if path == wire::flags::FLAGS_PATH {
//!     let reply = server::handle_flags(&access, &flags, &user.sub, method, &body, now).await;
//! }
//! if path == wire::flags::PERSONAS_PATH {
//!     let reply = server::handle_personas(&access, &flags, &user.sub, method, &body, now).await;
//! }
//! ```
//!
//! Flags: only the admin (`appoint`) gets anything but a 403. Personas:
//! the admin and testers, each only ever for their own account.

use auth_sdk_authz::access::{Access, AccessError, AccessStore};
use auth_sdk_authz::flags::{FlagError, FlagService, FlagStore, HistoryEntry, State};

use super::Reply;
use super::page::called;
use crate::wire::flags::{
    ActiveView, FlagAction, FlagView, FlagsPage, PERSONA_FLAG, PersonOption, PersonaAction,
    PersonaView, PersonasPage, SettingView, StateView, YOU_ADMIN, flag_history_text,
};
use crate::wire::{GONE, HistoryLine};

/// What the Flags page says when the admin picks someone it doesn't list.
/// Nobody is given a setting by an ID typed or pasted in.
pub const PICK_FROM_LIST: &str = "pick the person from the list: only the admin and people with access can be given their own setting";

/// What either page says when the store fails.
const STORE_DOWN: &str =
    "flags couldn't be read or changed; nothing was changed, try again in a minute";

/// Answers one call to [`FLAGS_PATH`](crate::wire::flags::FLAGS_PATH) for
/// `actor` (the `sub` of a token the Worker verified). `GET` answers the
/// page; `POST` with a [`FlagAction`] changes one thing and answers the
/// page after it.
pub async fn handle_flags<A: AccessStore, F: FlagStore>(
    access: &Access<A>,
    flags: &FlagService<F>,
    actor: &str,
    method: &str,
    body: &str,
    now: u64,
) -> Reply {
    // Nothing is read, parsed or changed for someone who may not appoint.
    match access.may_appoint(actor).await {
        Ok(()) => {}
        Err(AccessError::Store(_)) => return Reply::error(503, STORE_DOWN),
        Err(_) => return refused(&FlagError::Forbidden),
    }
    match method {
        "GET" => {}
        "POST" => match serde_json::from_str::<FlagAction>(body) {
            Ok(action) => {
                if let Err(reply) = act(access, flags, actor, &action, now).await {
                    return reply;
                }
            }
            Err(_) => return Reply::error(400, "that isn't something this page can do"),
        },
        _ => return Reply::error(405, "use GET or POST"),
    }
    match flags_page(access, flags, actor, now).await {
        Ok(page) => Reply::json(200, &page),
        Err(error) => refused(&error),
    }
}

/// Answers one call to [`PERSONAS_PATH`](crate::wire::flags::PERSONAS_PATH)
/// for `actor`: `GET` answers the page and their own persona, `POST` with
/// a [`PersonaAction`] turns their own on or off. Only the admin and
/// testers; there is no way to name anyone else.
pub async fn handle_personas<A: AccessStore, F: FlagStore>(
    access: &Access<A>,
    flags: &FlagService<F>,
    actor: &str,
    method: &str,
    body: &str,
    now: u64,
) -> Reply {
    if !access.may_use_personas(actor).await {
        return refused(&FlagError::Forbidden);
    }
    match method {
        "GET" => {}
        "POST" => {
            let done = match serde_json::from_str::<PersonaAction>(body) {
                Ok(PersonaAction::Start { persona }) => flags
                    .start_persona(access, actor, &persona, now)
                    .await
                    .map(|_| ()),
                Ok(PersonaAction::Stop) => flags.stop_persona(actor, now).await.map(|_| ()),
                Err(_) => return Reply::error(400, "that isn't something this page can do"),
            };
            if let Err(error) = done {
                return refused(&error);
            }
        }
        _ => return Reply::error(405, "use GET or POST"),
    }
    Reply::json(200, &personas_page(access, flags, actor, now).await)
}

/// The persona banner's facts for `sub`, for an app's own "who am I"
/// answer: their persona while one is on, else `None` (also when the
/// store can't be read, which means no persona).
pub async fn active_persona<F: FlagStore>(
    flags: &FlagService<F>,
    sub: &str,
    now: u64,
) -> Option<ActiveView> {
    flags
        .resolve(Some(sub), now)
        .await
        .persona()
        .map(|p| ActiveView {
            key: p.key.clone(),
            name: p.name.clone(),
            expires_at: p.expires_at,
        })
}

fn refused(error: &FlagError) -> Reply {
    match error {
        FlagError::Forbidden => Reply::error(403, "you can't change this"),
        FlagError::Store(_) => Reply::error(503, STORE_DOWN),
        _ => Reply::error(400, &error.to_string()),
    }
}

async fn act<A: AccessStore, F: FlagStore>(
    access: &Access<A>,
    flags: &FlagService<F>,
    actor: &str,
    action: &FlagAction,
    now: u64,
) -> Result<(), Reply> {
    let done = match action {
        FlagAction::SetState { flag, state, why } => {
            let state = match state {
                StateView::Off => State::Off,
                StateView::On => State::On,
                StateView::Some => State::Some,
            };
            flags.set_state(access, actor, flag, state, why, now).await
        }
        FlagAction::SetFor {
            sub,
            flag,
            choice,
            why,
            ends_at,
        } => {
            if !known(access, actor, sub).await {
                return Err(Reply::error(400, PICK_FROM_LIST));
            }
            flags
                .set_for(access, actor, sub, flag, choice, why, *ends_at, now)
                .await
        }
        FlagAction::ClearFor { sub, flag, why } => {
            flags.clear_for(access, actor, sub, flag, why, now).await
        }
    };
    done.map(|_| ()).map_err(|e| refused(&e))
}

/// Whether `sub` is someone the page lists: the admin or someone with a
/// level.
async fn known<A: AccessStore>(access: &Access<A>, actor: &str, sub: &str) -> bool {
    access.is_sealed_admin(sub)
        || access
            .appointments(actor)
            .await
            .is_ok_and(|people| people.iter().any(|p| p.sub == sub))
}

async fn flags_page<A: AccessStore, F: FlagStore>(
    access: &Access<A>,
    flags: &FlagService<F>,
    actor: &str,
    now: u64,
) -> Result<FlagsPage, FlagError> {
    let states = flags.states_for_admin(access, actor).await?;
    let settings = flags.user_settings(access, actor).await?;
    let history = flags.history(access, actor).await?;
    let appointed = access
        .appointments(actor)
        .await
        .map_err(|_| FlagError::Forbidden)?;

    let mut people: Vec<PersonOption> = access
        .sealed_admin_subs()
        .map(|sub| PersonOption {
            sub: sub.to_owned(),
            who: YOU_ADMIN.to_owned(),
        })
        .collect();
    let mut names = called(access, &appointed);
    people.extend(appointed.iter().map(|p| PersonOption {
        sub: p.sub.clone(),
        who: names.get(&p.sub).cloned().unwrap_or_default(),
    }));
    let admins = access.sealed_admin_subs();
    names.extend(admins.map(|sub| (sub.to_owned(), YOU_ADMIN.to_owned())));
    let who = |sub: &str| names.get(sub).map_or(GONE, String::as_str).to_owned();

    let views = flags
        .flags()
        .flags()
        .iter()
        .map(|flag| FlagView {
            key: flag.key.clone(),
            description: flag.description.clone(),
            choices: flag.choices.clone(),
            default: flag.default.clone(),
            on: flag.on.clone(),
            people_only: flag.people_only.clone(),
            state: states
                .iter()
                .find(|s| s.flag == flag.key)
                .and_then(|s| StateView::parse(&s.state))
                .unwrap_or(StateView::Off),
            people: settings
                .iter()
                .filter(|s| s.flag == flag.key && s.live(now) && flag.has(&s.choice))
                .map(|s| SettingView {
                    sub: s.sub.clone(),
                    who: who(&s.sub),
                    choice: s.choice.clone(),
                    ends_at: s.expires_at,
                    why: s.why.clone(),
                })
                .collect(),
        })
        .collect();

    let persona_name = |key: &str| {
        flags
            .personas()
            .get(key)
            .map_or_else(|| key.to_owned(), |p| p.name.clone())
    };
    let line = |entry: &HistoryEntry| {
        let persona = entry.flag == PERSONA_FLAG;
        let shown = |value: Option<&String>| {
            value.map(|v| if persona { persona_name(v) } else { v.clone() })
        };
        HistoryLine {
            id: entry.id,
            at: entry.at,
            text: flag_history_text(
                &who(&entry.actor_sub),
                &who(&entry.sub),
                &entry.flag,
                shown(entry.before.as_ref()).as_deref(),
                shown(entry.after.as_ref()).as_deref(),
                entry.sub == auth_sdk_authz::flags::EVERYONE,
            ),
        }
    };

    Ok(FlagsPage {
        flags: views,
        people,
        history: history.iter().rev().map(line).collect(),
    })
}

async fn personas_page<A: AccessStore, F: FlagStore>(
    access: &Access<A>,
    flags: &FlagService<F>,
    actor: &str,
    now: u64,
) -> PersonasPage {
    let declared = flags.personas();
    let personas = declared
        .personas()
        .iter()
        .map(|p| PersonaView {
            key: p.key.clone(),
            name: p.name.clone(),
            description: p.description.clone(),
            level: p
                .level
                .as_deref()
                .and_then(|l| access.levels().get(l))
                .map(|l| l.name.clone()),
            sample: p.sample.as_deref().and_then(|key| {
                declared
                    .samples()
                    .iter()
                    .find(|s| s.key == key)
                    .map(|s| s.description.clone())
            }),
            flags: p
                .flags
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        })
        .collect();
    PersonasPage {
        personas,
        active: active_persona(flags, actor, now).await,
    }
}

#[cfg(test)]
mod tests;
