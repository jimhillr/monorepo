//! The status paths every deployed Worker answers
//! ([deploy decision 0002](../../../deploy/docs/decisions/0002-status-endpoints.md)):
//! `/livez`, `/readyz`, `/startupz`, `/healthz` and `/infoz`, with no
//! sign-in. Plain Rust, so `cargo test` checks the answers natively; the
//! Worker glue only gathers the [`Check`]s and the deploy's `DEPLOY_*`
//! vars.
//!
//! - `/livez` never looks at a dependency: answering at all is the answer.
//! - `/startupz` passes once the Worker's config parsed (its `config`
//!   checks).
//! - `/readyz` and `/healthz` pass when every check does: the config, the
//!   `AUTHZ_RELATIONSHIPS` secret, the bindings and a one-row D1 read
//!   (cached 30 seconds per isolate by the glue).
//! - `/infoz` is what the deploy shipped, the same for every call until
//!   the next one, so it may be cached.
//!
//! Every answer says `live` or `degraded` and never why: no check's name, no
//! `?verbose` list (standards/docs/security.md, rule 12). The glue logs which
//! checks failed ([`failing`]), for whoever can read the Worker's logs.

use serde_json::json;

/// The service's name on `/healthz` and `/infoz`.
pub const SERVICE_ID: &str = "blue-eel-api";

/// What a status path asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Probe {
    Live,
    Ready,
    Startup,
    Health,
    Info,
}

/// A status request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ask {
    pub probe: Probe,
    /// A method other than `GET` or `HEAD`: a `405`.
    pub wrong_method: bool,
}

/// The paths `wrangler.toml`'s `run_worker_first` must send here, so the
/// static assets' single-page fallback never answers them.
pub const PATHS: [&str; 5] = ["/livez", "/readyz", "/startupz", "/healthz", "/infoz"];

/// Which status request `method` (upper case) and `path` make, or `None` for
/// any other request.
#[must_use]
pub fn ask(method: &str, path: &str) -> Option<Ask> {
    let probe = match path {
        "/livez" => Probe::Live,
        "/readyz" => Probe::Ready,
        "/startupz" => Probe::Startup,
        "/healthz" => Probe::Health,
        "/infoz" => Probe::Info,
        _ => return None,
    };
    Some(Ask {
        probe,
        wrong_method: !matches!(method, "GET" | "HEAD"),
    })
}

/// One thing `/readyz` and `/healthz` look at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Check {
    /// `component:measurement`, like `secret:AUTHZ_RELATIONSHIPS`. Only the
    /// log says it.
    pub name: &'static str,
    /// `config`, `datastore` or `system`.
    pub component: &'static str,
    pub ok: bool,
}

impl Check {
    /// Whether `/startupz` counts it: the config read once at startup.
    fn at_startup(self) -> bool {
        self.component == "config"
    }
}

/// What the deploy wrote into the Worker's `DEPLOY_*` vars.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Deploy {
    pub project: String,
    pub commit: String,
    pub time: String,
    pub run: String,
}

/// A status answer, before it becomes a `worker::Response`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub content_type: &'static str,
    pub cache: &'static str,
    pub body: String,
}

impl Answer {
    fn text(status: u16, body: String) -> Self {
        Self {
            status,
            content_type: "text/plain; charset=utf-8",
            cache: "no-store",
            body,
        }
    }
}

/// The names of the checks that failed, for the log.
#[must_use]
pub fn failing(checks: &[Check]) -> Vec<&'static str> {
    checks.iter().filter(|c| !c.ok).map(|c| c.name).collect()
}

/// The answer to `ask`, given the `checks` and what the deploy wrote.
#[must_use]
pub fn answer(ask: Ask, checks: &[Check], deploy: &Deploy) -> Answer {
    if ask.wrong_method {
        return Answer::text(405, "method not allowed\n".into());
    }
    let ok = checks.iter().all(|c| c.ok);
    match ask.probe {
        Probe::Live => says(true),
        Probe::Startup => says(checks.iter().filter(|c| c.at_startup()).all(|c| c.ok)),
        Probe::Ready => says(ok),
        Probe::Health => health(ok),
        Probe::Info => info(deploy),
    }
}

/// The one word for how the Worker is, and its status code.
fn word(ok: bool) -> (u16, &'static str) {
    if ok { (200, "live") } else { (503, "degraded") }
}

fn says(ok: bool) -> Answer {
    let (status, word) = word(ok);
    Answer::text(status, format!("{word}\n"))
}

/// The same word as JSON, with where the versions are.
fn health(ok: bool) -> Answer {
    let (status, word) = word(ok);
    Answer {
        status,
        content_type: "application/json; charset=utf-8",
        cache: "no-store",
        body: json!({
            "status": word,
            "serviceId": SERVICE_ID,
            "links": { "info": "/infoz" },
        })
        .to_string(),
    }
}

/// What is running, from the deploy's vars; `404` when the deploy didn't
/// write them (a local `wrangler dev`).
fn info(deploy: &Deploy) -> Answer {
    if deploy.commit.is_empty() {
        return Answer {
            status: 404,
            content_type: "application/json; charset=utf-8",
            cache: "no-store",
            body: json!({ "error": "the deploy wrote no build facts" }).to_string(),
        };
    }
    let body = json!({
        "serviceId": SERVICE_ID,
        "project": deploy.project,
        "plane": "product",
        "kind": "service",
        "version": env!("CARGO_PKG_VERSION"),
        "commit": deploy.commit,
        "deployed_at": deploy.time,
        "run": deploy.run,
        "dependencies": {
            "services": [
                { "name": "auth0", "healthz": null },
                { "name": "cloudflare-d1", "healthz": null },
            ],
        },
        "links": { "health": "/healthz", "version": "/version.json" },
    });
    Answer {
        status: 200,
        content_type: "application/json; charset=utf-8",
        cache: "public, max-age=300",
        body: body.to_string(),
    }
}

#[cfg(test)]
mod tests;
