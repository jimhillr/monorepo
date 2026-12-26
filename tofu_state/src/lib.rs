//! `jimhillr-tofu-state`: OpenTofu's `http` state backend as a Cloudflare
//! Worker, with state in the D1 database `jimhillr-tofu-state` (decision
//! 0009). The protocol is in [`backend`]; this file only connects it to the
//! Workers runtime and D1.
//!
//! Nothing here logs a request body: the bodies are encrypted state, and the
//! Worker never sees the passphrase, but they still stay out of logs.

pub mod backend;

/// The body of `GET /version.json`: what is deployed, for agents debugging
/// the live Worker (`deploy/AGENTS.md`). `var` reads the `DEPLOY_*` vars that
/// `mise run deploy` passes to `wrangler deploy`; a missing one is empty.
pub fn version_json(var: impl Fn(&str) -> Option<String>) -> String {
    let field = |name: &str| serde_json::Value::String(var(name).unwrap_or_default());
    serde_json::json!({
        "project": field("DEPLOY_PROJECT"),
        "commit": field("DEPLOY_COMMIT"),
        "deployed_at": field("DEPLOY_TIME"),
        "run": field("DEPLOY_RUN"),
    })
    .to_string()
}

#[cfg(target_arch = "wasm32")]
mod worker_entry {
    use crate::backend::{self, KEEP_VERSIONS, Passwords, StoreError, Stored, WRITTEN_AT_HEADER};
    use wasm_bindgen::prelude::*;
    use worker::{Context, D1Database, Env, Request, Response, Result, event};

    #[wasm_bindgen(module = "cloudflare:workers")]
    extern "C" {
        #[wasm_bindgen(thread_local_v2, js_name = env)]
        static WORKER_ENV: JsValue;
    }

    /// The latest state of `stack` for a Worker bound to this one: a Workers
    /// RPC method, not a route, so nothing on the internet can call it. Only
    /// the job runner is bound (operate/job_runner), for the weekly drift
    /// check. [`backend::for_bound_worker`] has the answer's shape.
    ///
    /// # Errors
    ///
    /// When the Worker has no D1 binding, as a string.
    #[wasm_bindgen]
    pub async fn read_state(stack: String) -> std::result::Result<String, JsValue> {
        let env: Env = WORKER_ENV.with(|e| e.clone().unchecked_into());
        let db = env
            .d1("DB")
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        Ok(backend::for_bound_worker(&D1Store(db), &stack).await)
    }

    struct D1Store(D1Database);

    fn store_error(e: worker::Error) -> StoreError {
        StoreError(e.to_string())
    }

    impl backend::Store for D1Store {
        async fn state(&self, stack: &str) -> std::result::Result<Option<Stored>, StoreError> {
            let rows = self
                .0
                .prepare(
                    "SELECT body, created_at FROM states WHERE stack = ?1 \
                     ORDER BY version DESC LIMIT 1",
                )
                .bind(&[JsValue::from_str(stack)])
                .map_err(store_error)?
                .raw::<String>()
                .await
                .map_err(store_error)?;
            Ok(rows.into_iter().next().and_then(|row| {
                let mut row = row.into_iter();
                Some(Stored {
                    body: row.next()?,
                    written_at: row.next()?,
                })
            }))
        }

        async fn put_state(&self, stack: &str, body: &str) -> std::result::Result<(), StoreError> {
            let stack_value = JsValue::from_str(stack);
            let insert = self
                .0
                .prepare(
                    "INSERT INTO states (stack, version, body) \
                     SELECT ?1, COALESCE(MAX(version), 0) + 1, ?2 FROM states WHERE stack = ?1",
                )
                .bind(&[stack_value.clone(), JsValue::from_str(body)])
                .map_err(store_error)?;
            let prune = self
                .0
                .prepare(
                    "DELETE FROM states WHERE stack = ?1 AND version <= \
                     (SELECT MAX(version) FROM states WHERE stack = ?1) - ?2",
                )
                .bind(&[stack_value, JsValue::from_f64(f64::from(KEEP_VERSIONS))])
                .map_err(store_error)?;
            // One batch is one transaction.
            self.0
                .batch(vec![insert, prune])
                .await
                .map_err(store_error)?;
            Ok(())
        }

        async fn lock(
            &self,
            stack: &str,
            id: &str,
            info: &str,
        ) -> std::result::Result<Option<String>, StoreError> {
            let taken = self
                .0
                .prepare(
                    "INSERT INTO locks (stack, id, info) VALUES (?1, ?2, ?3) \
                     ON CONFLICT (stack) DO NOTHING RETURNING id",
                )
                .bind(&[
                    JsValue::from_str(stack),
                    JsValue::from_str(id),
                    JsValue::from_str(info),
                ])
                .map_err(store_error)?
                .first::<String>(Some("id"))
                .await
                .map_err(store_error)?;
            if taken.is_some() {
                return Ok(None);
            }
            // Held by someone else. If they released it in between, report an
            // empty holder; OpenTofu retries and the next LOCK takes it.
            Ok(Some(
                self.holder(stack)
                    .await?
                    .map(|(_, info)| info)
                    .unwrap_or_else(|| "{}".to_string()),
            ))
        }

        async fn holder(
            &self,
            stack: &str,
        ) -> std::result::Result<Option<(String, String)>, StoreError> {
            let rows = self
                .0
                .prepare("SELECT id, info FROM locks WHERE stack = ?1")
                .bind(&[JsValue::from_str(stack)])
                .map_err(store_error)?
                .raw::<String>()
                .await
                .map_err(store_error)?;
            Ok(rows.into_iter().next().and_then(|row| {
                let mut row = row.into_iter();
                Some((row.next()?, row.next()?))
            }))
        }

        async fn unlock(&self, stack: &str, id: &str) -> std::result::Result<(), StoreError> {
            self.0
                .prepare("DELETE FROM locks WHERE stack = ?1 AND id = ?2")
                .bind(&[JsValue::from_str(stack), JsValue::from_str(id)])
                .map_err(store_error)?
                .run()
                .await
                .map_err(store_error)?;
            Ok(())
        }
    }

    fn secret(env: &Env, name: &str) -> String {
        env.secret(name).map(|s| s.to_string()).unwrap_or_default()
    }

    #[event(fetch)]
    async fn fetch(mut req: Request, env: Env, _ctx: Context) -> Result<Response> {
        // `Request::method` maps methods it doesn't know, such as LOCK, to
        // GET, so read the raw one.
        let method = req.inner().method();
        let url = req.url()?;
        // What is deployed, without a password: it names only a public
        // commit (deploy/AGENTS.md).
        if method == "GET" && url.path() == "/version.json" {
            let body = crate::version_json(|name| env.var(name).ok().map(|v| v.to_string()));
            let mut out = Response::ok(body)?;
            out.headers_mut().set("Content-Type", "application/json")?;
            out.headers_mut().set("Cache-Control", "no-store")?;
            return Ok(out);
        }
        let authorization = req.headers().get("Authorization")?;
        let body = req.bytes().await?;
        let read = secret(&env, "TOFU_STATE_READ_PASSWORD");
        let write = secret(&env, "TOFU_STATE_WRITE_PASSWORD");
        let store = D1Store(env.d1("DB")?);
        let response = backend::handle(
            &store,
            Passwords {
                read: &read,
                write: &write,
            },
            backend::Request {
                method: &method,
                path: url.path(),
                query: url.query().unwrap_or(""),
                authorization: authorization.as_deref(),
                body: &body,
            },
        )
        .await;
        if response.status == 500 {
            worker::console_error!("state store error on {method} {}", url.path());
        }
        let out = if response.body.is_empty() {
            Response::empty()?
        } else {
            Response::ok(response.body)?
        };
        let mut out = out.with_status(response.status);
        if let Some(written_at) = &response.written_at {
            out.headers_mut().set(WRITTEN_AT_HEADER, written_at)?;
        }
        let content_type = if response.status == 200 || response.status == 409 {
            "application/json"
        } else {
            "text/plain; charset=utf-8"
        };
        out.headers_mut().set("Content-Type", content_type)?;
        out.headers_mut().set("Cache-Control", "no-store")?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_json_reports_the_deploy_vars() {
        let body = super::version_json(|name| (name == "DEPLOY_COMMIT").then(|| "abc123".into()));
        let value: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        assert_eq!(value["commit"], "abc123");
        assert_eq!(value["deployed_at"], "");
    }
}
