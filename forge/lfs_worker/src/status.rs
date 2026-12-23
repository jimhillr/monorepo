//! The status paths every deployed thing answers (deploy decision 0002):
//! `/livez`, `/readyz`, `/startupz`, `/healthz`, `/infoz` and
//! `/version.json`, with no sign-in. Plain Rust, so `cargo test` checks
//! the answers; the glue gathers the [`Check`]s and the deploy's
//! `DEPLOY_*` vars.
//!
//! - `/livez` never looks at a dependency: answering at all is the answer.
//! - `/startupz` passes once the config checks pass (the committed
//!   `lfs.toml` and the Access vars).
//! - `/readyz` and `/healthz` pass when every check does, the R2 binding
//!   included.
//! - `/infoz` and `/version.json` are what the deploy shipped.
//!
//! A failing check names itself and a fixed reason, never an error's text,
//! and nothing here names the bucket or any object.

use serde_json::json;

/// The service's name on `/healthz` and `/infoz`.
pub const SERVICE_ID: &str = "forge-lfs";

/// One thing `/readyz` and `/healthz` look at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Check {
    /// `component:measurement`, like `binding:LFS`.
    pub name: &'static str,
    /// Whether it passed.
    pub ok: bool,
    /// Why it failed, fixed text.
    pub why: &'static str,
}

impl Check {
    fn at_startup(self) -> bool {
        self.name.starts_with("config:")
    }
}

/// What the deploy shipped, from its `DEPLOY_*` vars.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Deploy {
    pub project: String,
    pub commit: String,
    pub time: String,
    pub run: String,
}

/// An answer for the glue to send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub content_type: &'static str,
    pub cache_control: &'static str,
    pub body: String,
}

const TEXT: &str = "text/plain; charset=utf-8";
const NO_STORE: &str = "no-store";

fn probe(checks: &[Check], verbose: bool) -> Answer {
    let ok = checks.iter().all(|c| c.ok);
    let body = if verbose {
        let mut lines: Vec<String> = checks
            .iter()
            .map(|c| {
                if c.ok {
                    format!("[+]{} ok", c.name)
                } else {
                    format!("[-]{} failed: {}", c.name, c.why)
                }
            })
            .collect();
        lines.push(if ok { "ok".into() } else { "failed".into() });
        lines.join("\n")
    } else if ok {
        "ok".into()
    } else {
        "failed".into()
    };
    Answer {
        status: if ok { 200 } else { 503 },
        content_type: TEXT,
        cache_control: NO_STORE,
        body,
    }
}

/// The answer for a status request, or `None` when `path` is not one.
#[must_use]
pub fn answer(
    method: &str,
    path: &str,
    query: &str,
    checks: &[Check],
    deploy: &Deploy,
) -> Option<Answer> {
    if method != "GET" && method != "HEAD" {
        return None;
    }
    let verbose = query
        .split('&')
        .any(|p| p == "verbose" || p.starts_with("verbose="));
    let startup: Vec<Check> = checks.iter().copied().filter(|c| c.at_startup()).collect();
    Some(match path {
        "/livez" => probe(&[], verbose),
        "/startupz" => probe(&startup, verbose),
        "/readyz" => probe(checks, verbose),
        "/healthz" => {
            let ok = checks.iter().all(|c| c.ok);
            let list: serde_json::Map<String, serde_json::Value> = checks
                .iter()
                .map(|c| {
                    let mut one = json!({ "status": if c.ok { "pass" } else { "fail" } });
                    if !c.ok {
                        one["output"] = json!(c.why);
                    }
                    (c.name.to_owned(), json!([one]))
                })
                .collect();
            Answer {
                status: if ok { 200 } else { 503 },
                content_type: "application/health+json",
                cache_control: NO_STORE,
                body: json!({
                    "status": if ok { "pass" } else { "fail" },
                    "serviceId": SERVICE_ID,
                    "checks": list,
                    "links": { "info": "/infoz" },
                })
                .to_string(),
            }
        }
        "/infoz" => Answer {
            status: 200,
            content_type: "application/json",
            cache_control: "public, max-age=300",
            body: json!({
                "serviceId": SERVICE_ID,
                "plane": "dev",
                "kind": "service",
                "version": deploy.commit,
                "commit": deploy.commit,
                "deployed_at": deploy.time,
                "run": deploy.run,
                "dependencies": { "services": [{ "name": "cloudflare-r2", "healthz": null }] },
                "links": { "health": "/healthz", "version": "/version.json" },
            })
            .to_string(),
        },
        "/version.json" => Answer {
            status: 200,
            content_type: "application/json",
            cache_control: NO_STORE,
            body: json!({
                "project": deploy.project,
                "commit": deploy.commit,
                "deployed_at": deploy.time,
                "run": deploy.run,
            })
            .to_string(),
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checks(binding_ok: bool) -> Vec<Check> {
        vec![
            Check {
                name: "config:lfs.toml",
                ok: true,
                why: "",
            },
            Check {
                name: "binding:LFS",
                ok: binding_ok,
                why: "the R2 binding is missing",
            },
        ]
    }

    fn ask(path: &str, query: &str, binding_ok: bool) -> Option<Answer> {
        let deploy = Deploy {
            project: "forge/lfs_worker".into(),
            commit: "abc".into(),
            time: "2026-12-23T00:00:00Z".into(),
            run: String::new(),
        };
        answer("GET", path, query, &checks(binding_ok), &deploy)
    }

    #[test]
    fn livez_and_startupz_pass_without_the_bucket() {
        assert_eq!(ask("/livez", "", false).map(|a| a.status), Some(200));
        assert_eq!(ask("/startupz", "", false).map(|a| a.status), Some(200));
    }

    #[test]
    fn readyz_and_healthz_need_every_check() -> Result<(), &'static str> {
        assert_eq!(ask("/readyz", "", true).map(|a| a.status), Some(200));
        let failed = ask("/readyz", "verbose", false).ok_or("not a status path")?;
        assert_eq!(failed.status, 503);
        assert!(
            failed
                .body
                .contains("[-]binding:LFS failed: the R2 binding is missing")
        );
        let health = ask("/healthz", "", false).ok_or("not a status path")?;
        assert_eq!(health.status, 503);
        assert!(health.body.contains(r#""status":"fail""#));
        Ok(())
    }

    #[test]
    fn infoz_and_version_say_what_shipped() -> Result<(), &'static str> {
        let info = ask("/infoz", "", true).ok_or("not a status path")?;
        assert!(info.body.contains(r#""commit":"abc""#));
        assert_eq!(info.cache_control, "public, max-age=300");
        let version = ask("/version.json", "", true).ok_or("not a status path")?;
        assert!(version.body.contains(r#""project":"forge/lfs_worker""#));
        Ok(())
    }

    #[test]
    fn other_paths_and_methods_are_not_status() {
        assert_eq!(ask("/ci/objects/batch", "", true), None);
        assert_eq!(
            answer("POST", "/livez", "", &checks(true), &Deploy::default()),
            None
        );
    }
}
