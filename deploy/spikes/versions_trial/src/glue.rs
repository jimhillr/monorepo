//! The Worker: which version answered, what its crons ran on, and a read of
//! the shared database. Built only for wasm.

use serde_json::{Value, json};
use worker::{
    Context, Env, Request, Response, Result, ScheduleContext, ScheduledEvent, console_error, event,
};

fn var(env: &Env, name: &str) -> String {
    env.var(name).map(|v| v.to_string()).unwrap_or_default()
}

async fn rows(env: &Env, sql: &str) -> Result<Vec<Value>> {
    env.d1("DB")?.prepare(sql).all().await?.results()
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let version = var(&env, "TRIAL_VERSION");
    let body = match req.path().as_str() {
        "/version.json" => json!({
            "project": var(&env, "DEPLOY_PROJECT"),
            "commit": var(&env, "DEPLOY_COMMIT"),
            "deployed_at": var(&env, "DEPLOY_TIME"),
            "run": var(&env, "DEPLOY_RUN"),
            "trial": version,
        }),
        "/crons" => json!(
            rows(
                &env,
                "SELECT id, version, cron, at FROM cron_runs ORDER BY id"
            )
            .await?
        ),
        // Version b reads the column the second migration adds.
        "/items" if version == "b" => json!({
            "trial": version,
            "items": rows(&env, "SELECT id, name, note FROM items").await?,
        }),
        "/items" => json!({
            "trial": version,
            "items": rows(&env, "SELECT id, name FROM items").await?,
        }),
        _ => return Response::error("not found", 404),
    };
    let mut response = Response::from_json(&body)?;
    response.headers_mut().set("Cache-Control", "no-store")?;
    Ok(response)
}

#[event(scheduled)]
async fn scheduled(event: ScheduledEvent, env: Env, _ctx: ScheduleContext) {
    let kept = async {
        env.d1("DB")?
            .prepare("INSERT INTO cron_runs (version, cron) VALUES (?1, ?2)")
            .bind(&[var(&env, "TRIAL_VERSION").into(), event.cron().into()])?
            .run()
            .await
    };
    if let Err(e) = kept.await {
        console_error!("cron row not kept: {e}");
    }
}
