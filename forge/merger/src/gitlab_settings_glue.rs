//! Reads and puts back the GitLab project settings in
//! [`crate::gitlab_settings`], with the gate's own GitLab token.

use worker::{Env, Method, Result, console_log};

use crate::coord_glue::GitLab;
use crate::gitlab_settings::to_write;

fn err(e: impl std::fmt::Display) -> worker::Error {
    worker::Error::RustError(e.to_string())
}

/// The most GitLab calls [`keep`] makes: a read and a write.
pub const CALLS: u32 = 2;

/// Puts back any setting that differs. `Ok` means GitLab has them all.
/// GitLab's answer holds the project's runner token, so it is never logged.
///
/// # Errors
///
/// GitLab couldn't be read or written, or `DRY_RUN` stopped a needed write.
pub async fn keep(env: &Env) -> Result<()> {
    let mut gitlab = GitLab::new(env)?;
    let text = gitlab
        .get_text("")
        .await
        .map_err(|e| err(format!("reading the project: {e}")))?;
    let project = serde_json::from_str(&text).map_err(|_| err("GitLab's project isn't JSON"))?;
    let Some(body) = to_write(&project).map_err(err)? else {
        return Ok(());
    };
    if env.var("DRY_RUN").map_or(true, |v| v.to_string() != "0") {
        return Err(err(format!("dry run: would set {body} on GitLab")));
    }
    let after = gitlab.write(Method::Put, "", Some(&body)).await?;
    if to_write(&after).map_err(err)?.is_some() {
        return Err(err(format!("GitLab took {body} but didn't keep it")));
    }
    console_log!("gitlab settings: set {body}");
    Ok(())
}
