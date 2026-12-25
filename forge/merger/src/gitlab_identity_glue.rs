//! Reads the gate's own GitLab account and adds what
//! [`crate::gitlab_identity`] finds missing, with the gate's own token.

use serde_json::Value;
use worker::{Env, Method, Result, console_log};

use crate::coord_glue::GitLab;
use crate::gitlab_identity::missing;

fn err(e: impl std::fmt::Display) -> worker::Error {
    worker::Error::RustError(e.to_string())
}

/// Adds the signing key and the committer's address if the account lacks
/// them. Does nothing without a signing key. At most five GitLab calls.
///
/// # Errors
///
/// GitLab couldn't be read or written, or `DRY_RUN` stopped a needed write.
pub async fn keep(env: &Env) -> Result<()> {
    let Some(signer) = crate::signing_glue::key(env) else {
        return Ok(());
    };
    let mut gitlab = GitLab::account(env)?;
    let user = read(&mut gitlab, "").await?;
    let keys = read(&mut gitlab, "keys?per_page=100").await?;
    let emails = read(&mut gitlab, "emails?per_page=100").await?;
    let lacks = missing(&user, &keys, &emails, &signer.public_key()).map_err(err)?;
    if lacks.unconfirmed {
        console_log!("gitlab identity: the committer's address waits to be confirmed");
    }
    let dry = env.var("DRY_RUN").map_or(true, |v| v.to_string() != "0");
    for (path, body) in [("keys", lacks.key), ("emails", lacks.email)] {
        let Some(body) = body else { continue };
        if dry {
            return Err(err(format!("dry run: would add to {path}")));
        }
        gitlab.write(Method::Post, path, Some(&body)).await?;
        console_log!("gitlab identity: added to {path}");
    }
    Ok(())
}

async fn read(gitlab: &mut GitLab, path: &str) -> Result<Value> {
    let text = gitlab.get_text(path).await?;
    serde_json::from_str(&text).map_err(|_| err("GitLab's answer isn't JSON"))
}
