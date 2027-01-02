//! The status paths every deployed thing answers (deploy decision 0002).
//! Anyone can ask, so they say `live` or `degraded` and never why
//! (standards/docs/security.md, rule 12); the glue logs what failed.

use serde_json::{Value, json};

/// A JSON or plain-text answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub content_type: &'static str,
    pub body: String,
}

fn word(ok: bool) -> &'static str {
    if ok { "live" } else { "degraded" }
}

fn text(ok: bool) -> Answer {
    Answer {
        status: if ok { 200 } else { 503 },
        content_type: "text/plain; charset=utf-8",
        body: word(ok).into(),
    }
}

/// The answer to `GET path`, or `None` when it isn't a status path.
/// `target_ok` is whether a target answered; `var` reads the `DEPLOY_*` vars
/// that `mise run deploy` passes.
#[must_use]
pub fn answer(path: &str, target_ok: bool, var: impl Fn(&str) -> Option<String>) -> Option<Answer> {
    Some(match path {
        // Never looks at a target: answering at all is the answer.
        "/livez" | "/startupz" => text(true),
        "/readyz" => text(target_ok),
        "/healthz" => Answer {
            status: if target_ok { 200 } else { 503 },
            content_type: "application/health+json",
            body: json!({
                "status": word(target_ok),
                "serviceId": "deploy-service",
            })
            .to_string(),
        },
        "/infoz" | "/version.json" => {
            let field = |name: &str| Value::String(var(name).unwrap_or_default());
            Answer {
                status: 200,
                content_type: "application/json",
                body: json!({
                    "project": field("DEPLOY_PROJECT"),
                    "commit": field("DEPLOY_COMMIT"),
                    "deployed_at": field("DEPLOY_TIME"),
                    "run": field("DEPLOY_RUN"),
                })
                .to_string(),
            }
        }
        _ => return None,
    })
}
