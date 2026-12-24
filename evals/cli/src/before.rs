//! A `load` eval's `before`: one request to the local Worker, made just
//! before the load, whose answer holds the short-lived token the load's
//! requests carry (`evals_model::Before`).

use std::time::Duration;

use evals_model::Before;
use serde_json::Value;

use crate::http::{SYNTHETIC_HEADER, USER_AGENT};
use crate::load::{Oha, expand};

/// Giving up on a Worker on this machine takes no longer than this.
const TIMEOUT: Duration = Duration::from_secs(30);

/// One request to the local Worker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    pub method: String,
    pub url: String,
    pub header: Option<(String, String)>,
    pub body: String,
}

/// Makes `before`'s request to `base`, which the caller has checked is
/// loopback, and returns the field it takes.
pub fn run(
    before: &Before,
    base: &str,
    oha: &dyn Oha,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<String, String> {
    let header = match &before.header {
        Some(header) => expand(header, env)?
            .split_once(':')
            .map(|(name, value)| (name.trim().to_string(), value.trim().to_string())),
        None => None,
    };
    let answer = oha.ask(&Ask {
        method: before.method.clone().unwrap_or_else(|| "GET".into()),
        url: format!("{base}{}", before.path),
        header,
        body: expand(before.body.as_deref().unwrap_or_default(), env)?,
    })?;
    serde_json::from_str::<Value>(&answer)
        .ok()
        .and_then(|json| json[&before.take].as_str().map(String::from))
        .ok_or_else(|| format!("{} answered no text field `{}`", before.path, before.take))
}

/// Sends `ask` for real. Anything but a 200 is an error with its status.
/// Redirects aren't followed, so nothing off this machine is ever asked.
pub fn send(ask: &Ask) -> Result<String, String> {
    let fail = |e: &dyn std::fmt::Display| format!("{} {}: {e}", ask.method, ask.url);
    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .max_redirects_will_error(false)
        .timeout_global(Some(TIMEOUT))
        .user_agent(USER_AGENT)
        .build()
        .new_agent();
    let mut request = ureq::http::Request::builder()
        .method(ask.method.as_str())
        .uri(&ask.url)
        .header(SYNTHETIC_HEADER.0, SYNTHETIC_HEADER.1);
    if let Some((name, value)) = &ask.header {
        request = request.header(name, value);
    }
    let request = request.body(ask.body.clone()).map_err(|e| fail(&e))?;
    let mut response = agent.run(request).map_err(|e| fail(&e))?;
    let status = response.status().as_u16();
    let body = response.body_mut().read_to_string().map_err(|e| fail(&e))?;
    if status == 200 {
        Ok(body)
    } else {
        Err(fail(&format!("HTTP {status}: {}", body.trim())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stub;

    #[test]
    fn asks_the_local_worker_and_reads_its_answer() -> Result<(), String> {
        let (url, _stub) = stub::tests::serving(r#"{"pass":"v1.a.b"}"#)?;
        let ask = Ask {
            method: "POST".into(),
            url: format!("{url}/v1/pass"),
            header: Some(("Origin".into(), url)),
            body: r#"{"token":"perf"}"#.into(),
        };
        assert_eq!(send(&ask)?, r#"{"pass":"v1.a.b"}"#);
        Ok(())
    }
}
