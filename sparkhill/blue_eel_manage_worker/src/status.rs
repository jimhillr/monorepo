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
//! A failing check names itself and a fixed reason, never an error's text
//! or a secret's value (decision 0002 point 8).

use serde_json::{Map, Value, json};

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

/// A status request: the probe, whether `?verbose` asked for the list of
/// checks, and the one check `/<probe>/<check>` named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    pub probe: Probe,
    pub verbose: bool,
    pub only: Option<String>,
    /// A method other than `GET` or `HEAD`: a `405`.
    pub wrong_method: bool,
}

/// The paths `wrangler.toml`'s `run_worker_first` must send here, so the
/// static assets' single-page fallback never answers them.
pub const PATHS: [&str; 5] = ["/livez", "/readyz", "/startupz", "/healthz", "/infoz"];

/// Which status request `method` (upper case), `path` and `query` (without
/// the `?`) make, or `None` for any other request.
#[must_use]
pub fn ask(method: &str, path: &str, query: &str) -> Option<Ask> {
    let (head, only) = match path.trim_start_matches('/').split_once('/') {
        Some((head, rest)) if !rest.is_empty() && !rest.contains('/') => {
            (head, Some(rest.to_owned()))
        }
        Some(_) => return None,
        None => (path.trim_start_matches('/'), None),
    };
    let probe = match head {
        "livez" => Probe::Live,
        "readyz" => Probe::Ready,
        "startupz" => Probe::Startup,
        "healthz" if only.is_none() => Probe::Health,
        "infoz" if only.is_none() => Probe::Info,
        _ => return None,
    };
    let verbose = query
        .split('&')
        .any(|p| p == "verbose" || p.starts_with("verbose="));
    Some(Ask {
        probe,
        verbose,
        only,
        wrong_method: !matches!(method, "GET" | "HEAD"),
    })
}

/// One thing `/readyz` and `/healthz` look at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Check {
    /// `component:measurement`, like `secret:AUTHZ_RELATIONSHIPS`.
    pub name: &'static str,
    /// The health format's `componentType`: `config`, `datastore` or
    /// `system`.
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

/// The answer to `ask`, given the `checks` and what the deploy wrote.
#[must_use]
pub fn answer(ask: &Ask, checks: &[Check], deploy: &Deploy, now: &str) -> Answer {
    if ask.wrong_method {
        return Answer::text(405, "method not allowed\n".into());
    }
    match ask.probe {
        Probe::Live => probe_text(ask, &[], "ping"),
        Probe::Startup => {
            let config: Vec<Check> = checks.iter().copied().filter(|c| c.at_startup()).collect();
            probe_text(ask, &config, "")
        }
        Probe::Ready => probe_text(ask, checks, ""),
        Probe::Health => health(checks, now),
        Probe::Info => info(deploy),
    }
}

/// `ok` or the failing checks, Kubernetes style: `[+]name ok` and
/// `[-]name failed` under `?verbose`, one check under `/<probe>/<name>`.
/// `/livez` has one check, `ping`, which answering proves.
fn probe_text(ask: &Ask, checks: &[Check], always: &'static str) -> Answer {
    let mut all: Vec<Check> = checks.to_vec();
    if !always.is_empty() {
        all.push(Check {
            name: always,
            component: "system",
            ok: true,
        });
    }
    if let Some(only) = &ask.only {
        return match all.iter().find(|c| c.name == only) {
            Some(c) if c.ok => Answer::text(200, "ok\n".into()),
            Some(c) => Answer::text(503, format!("[-]{} failed\n", c.name)),
            None => Answer::text(404, "no such check\n".into()),
        };
    }
    let ok = all.iter().all(|c| c.ok);
    let status = if ok { 200 } else { 503 };
    if !ask.verbose && ok {
        return Answer::text(status, "ok\n".into());
    }
    let mut body: String = all
        .iter()
        .map(|c| {
            if c.ok {
                format!("[+]{} ok\n", c.name)
            } else {
                format!("[-]{} failed\n", c.name)
            }
        })
        .collect();
    body.push_str(if ok { "ok\n" } else { "failed\n" });
    Answer::text(status, body)
}

/// The deep report in the IETF health check format
/// (`application/health+json`): health only, no versions.
fn health(checks: &[Check], now: &str) -> Answer {
    let ok = checks.iter().all(|c| c.ok);
    let mut list = Map::new();
    for c in checks {
        let status = if c.ok { "pass" } else { "fail" };
        list.insert(
            c.name.to_owned(),
            json!([{ "componentType": c.component, "status": status, "time": now }]),
        );
    }
    let body = json!({
        "status": if ok { "pass" } else { "fail" },
        "serviceId": SERVICE_ID,
        "checks": Value::Object(list),
        "links": { "info": "/infoz" },
    });
    Answer {
        status: if ok { 200 } else { 503 },
        content_type: "application/health+json",
        cache: "no-store",
        body: body.to_string(),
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
