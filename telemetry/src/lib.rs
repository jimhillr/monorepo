//! The `telemetry` Worker: one `POST /event` route that checks an event,
//! rate-limits it per client and writes it to Analytics Engine. See
//! `README.md` for the events and `standards/docs/plans/2026-11-deploy-feedback.md`
//! (phase 5) and `bear_down/docs/plans/2026-11-fan-feedback.md` for why.

pub mod event;

/// Security headers sent on every response (rule 3 in
/// `standards/docs/security.md`, checked by THR-007). The Worker only answers
/// with status codes and short error text, so the CSP allows nothing at all.
pub const SECURITY_HEADERS: [(&str, &str); 5] = [
    (
        "Content-Security-Policy",
        "default-src 'none'; frame-ancestors 'none'",
    ),
    ("X-Content-Type-Options", "nosniff"),
    ("Referrer-Policy", "no-referrer"),
    ("X-Frame-Options", "DENY"),
    (
        "Strict-Transport-Security",
        "max-age=31536000; includeSubDomains",
    ),
];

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
mod worker_glue {
    use crate::SECURITY_HEADERS;
    use crate::event::{self, MAX_BODY};
    use pay_gate::client::Client;
    use worker::{
        AnalyticsEngineDataPointBuilder, Context, Env, Headers, Method, Request, Response, Result,
        event,
    };

    /// A fresh set of headers holding the security headers.
    fn security_headers() -> Result<Headers> {
        let headers = Headers::new();
        for (name, value) in SECURITY_HEADERS {
            headers.set(name, value)?;
        }
        Ok(headers)
    }

    /// The security headers, for responses outside `/event`.
    fn secure(response: Response) -> Result<Response> {
        Ok(response.with_headers(security_headers()?))
    }

    /// CORS headers: any origin may post, since no event carries
    /// credentials, and `text/plain` bodies (as `navigator.sendBeacon`
    /// sends) need no preflight. Includes the security headers.
    fn cors(response: Response) -> Result<Response> {
        let headers = security_headers()?;
        headers.set("Access-Control-Allow-Origin", "*")?;
        headers.set("Access-Control-Allow-Methods", "POST, OPTIONS")?;
        headers.set(
            "Access-Control-Allow-Headers",
            "content-type, x-jimhillr-synthetic",
        )?;
        headers.set("Access-Control-Max-Age", "86400")?;
        Ok(response.with_headers(headers))
    }

    fn var(env: &Env, name: &str) -> Option<String> {
        env.var(name).ok().map(|v| v.to_string())
    }

    fn header(req: &Request, name: &str) -> Option<String> {
        req.headers().get(name).ok().flatten()
    }

    #[event(fetch)]
    async fn fetch(mut req: Request, env: Env, _ctx: Context) -> Result<Response> {
        let path = req.path();
        match (req.method(), path.as_str()) {
            (Method::Options, "/event") => cors(Response::empty()?.with_status(204)),
            (Method::Post, "/event") => {
                // Synthetic traffic (eval engine phase 3) is accepted and
                // dropped before anything else.
                if event::is_synthetic(|name| header(&req, name)) {
                    return cors(Response::empty()?.with_status(202));
                }
                let body = req.bytes().await?;
                if body.len() > MAX_BODY {
                    return cors(Response::error("body too large", 413)?);
                }
                let Ok(body) = String::from_utf8(body) else {
                    return cors(Response::error("body is not UTF-8", 400)?);
                };
                let point = match event::parse(&body) {
                    Ok(point) => point,
                    Err(error) => return cors(Response::error(error, 400)?),
                };
                // Do Not Track and Global Privacy Control drop what the page
                // sends by itself, before the rate limiter sees the address;
                // feedback a fan sends on purpose is kept (TELE-003).
                if event::is_dropped(|name| header(&req, name), &point) {
                    return cors(Response::empty()?.with_status(202));
                }
                let client = Client::sent_by(|name| header(&req, name));
                let limiter = env.rate_limiter("LIMITER")?;
                if !limiter.limit(client.limiter_key().into()).await?.success {
                    return cors(Response::error("too many events", 429)?);
                }
                let mut builder =
                    AnalyticsEngineDataPointBuilder::new().indexes([point.index.as_str()]);
                for blob in point.blobs {
                    builder = builder.add_blob(blob.as_str());
                }
                for double in point.doubles {
                    builder = builder.add_double(double);
                }
                builder.write_to(&env.analytics_engine("EVENTS")?)?;
                cors(Response::empty()?.with_status(202))
            }
            (_, "/event") => cors(Response::error("use POST", 405)?),
            (Method::Get, "/version.json") => {
                let headers = security_headers()?;
                headers.set("Content-Type", "application/json")?;
                headers.set("Cache-Control", "no-store")?;
                let body = crate::version_json(|name| var(&env, name));
                Ok(Response::ok(body)?.with_headers(headers))
            }
            _ => secure(Response::error("not found", 404)?),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SECURITY_HEADERS;

    fn value(name: &str) -> &'static str {
        SECURITY_HEADERS
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| *v)
            .unwrap_or_else(|| panic!("{name} is not sent"))
    }

    /// Every header rule 3 of `standards/docs/security.md` asks for.
    #[test]
    fn sends_the_security_headers() {
        let csp = value("Content-Security-Policy");
        assert!(csp.contains("default-src 'none'"), "{csp}");
        assert!(csp.contains("frame-ancestors 'none'"), "{csp}");
        assert_eq!(value("X-Content-Type-Options"), "nosniff");
        assert_eq!(value("Referrer-Policy"), "no-referrer");
        assert_eq!(value("X-Frame-Options"), "DENY");
        assert!(value("Strict-Transport-Security").starts_with("max-age="));
    }

    #[test]
    fn version_json_reports_the_deploy_vars() {
        let body = super::version_json(|name| match name {
            "DEPLOY_COMMIT" => Some("abc123".into()),
            "DEPLOY_TIME" => Some("2026-11-29T02:00:00Z".into()),
            _ => None,
        });
        let value: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        assert_eq!(value["commit"], "abc123");
        assert_eq!(value["deployed_at"], "2026-11-29T02:00:00Z");
        assert_eq!(value["project"], "");
    }
}
