//! Reads the gate's signing key and switch from the Worker's environment
//! ([`crate::signing`]).

use forge_commit::sign::Signer;
use worker::{Env, console_error};

use crate::signing::{KEY, SWITCH};

pub(crate) fn on(env: &Env) -> bool {
    env.var(SWITCH).is_ok_and(|v| v.to_string() == "1")
}

/// The key, `None` when it isn't set or can't be read.
pub(crate) fn key(env: &Env) -> Option<Signer> {
    Signer::from_secret(&env.secret(KEY).ok()?.to_string())
}

/// The key a landing signs with, `None` when signing is off.
pub(crate) fn for_landing(env: &Env) -> Option<Signer> {
    if !on(env) {
        return None;
    }
    let key = key(env);
    if key.is_none() {
        console_error!("land: {SWITCH} is on but {KEY} is missing or unreadable; landing unsigned");
    }
    key
}
