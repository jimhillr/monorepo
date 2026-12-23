//! One delivery: a signed POST over a service binding or HTTPS. Reads only
//! the answer's status and `Retry-After`, never its body.

use std::pin::pin;
use std::time::Duration;

use events_envelope::webhook::{
    CONTENT_TYPE, ID_HEADER, SIGNATURE_HEADER, Secret, TIMESTAMP_HEADER,
};
use events_envelope::{Deliver, Subscription};
use futures_util::future::{Either, select};
use worker::{Delay, Env, Fetch, Headers, Method, Request, RequestInit, RequestRedirect, Response};

use crate::log::Attempt;
use crate::retry::Outcome;

/// How long a subscriber has to answer. It should take the events in and
/// answer first, then do its work.
const PATIENCE: Duration = Duration::from_secs(10);

/// Tries one delivery.
pub async fn attempt(
    env: &Env,
    subscriptions: &[Subscription],
    attempt: &Attempt,
    now: i64,
) -> Outcome {
    let target = subscriptions
        .iter()
        .find(|s| s.key == attempt.subscription)
        .map(|s| &s.deliver);
    let (Some(target), Some(secret)) = (target, target.and_then(Deliver::secret)) else {
        return Outcome::Unreachable;
    };
    let Some(headers) = signed(env, secret, attempt, now) else {
        return Outcome::NoSecret;
    };
    match select(
        pin!(send(env, target, headers, &attempt.body)),
        Delay::from(PATIENCE),
    )
    .await
    {
        Either::Left((outcome, _)) => outcome,
        Either::Right(_) => Outcome::Timeout,
    }
}

/// The Standard Webhooks headers, or `None` without a good secret.
fn signed(env: &Env, secret: &str, attempt: &Attempt, now: i64) -> Option<Headers> {
    let secret = Secret::parse(&env.secret(secret).ok()?.to_string()).ok()?;
    let at = u64::try_from(now).ok()?;
    let signature = secret.sign(&attempt.id, at, &attempt.body).ok()?;
    let headers = Headers::new();
    for (name, value) in [
        (ID_HEADER, attempt.id.as_str()),
        (TIMESTAMP_HEADER, &at.to_string()),
        (SIGNATURE_HEADER, &signature),
        ("content-type", CONTENT_TYPE),
        ("user-agent", "jimhillr-event-hub"),
    ] {
        headers.set(name, value).ok()?;
    }
    Some(headers)
}

#[expect(
    clippy::disallowed_methods,
    reason = "the hub's one way out: only to a target in a reviewed subscription file"
)]
async fn send(env: &Env, target: &Deliver, headers: Headers, body: &str) -> Outcome {
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_headers(headers)
        // A redirect is not a yes, and would carry the events elsewhere.
        .with_redirect(RequestRedirect::Manual)
        .with_body(Some(body.into()));
    let answer = match target {
        Deliver::Binding { binding, path, .. } => {
            let Ok(service) = env.service(binding) else {
                return Outcome::NoBinding;
            };
            service
                .fetch(format!("https://subscriber{path}"), Some(init))
                .await
        }
        Deliver::Https { url, .. } => match Request::new_with_init(url, &init) {
            Ok(request) => Fetch::Request(request).send().await,
            Err(e) => Err(e),
        },
        Deliver::Pull => return Outcome::Unreachable,
    };
    answer.map_or(Outcome::Unreachable, |a| outcome(&a))
}

fn outcome(answer: &Response) -> Outcome {
    let status = answer.status_code();
    if (200..300).contains(&status) {
        return Outcome::Delivered;
    }
    let retry_after = answer.headers().get("retry-after").ok().flatten();
    Outcome::Refused {
        status,
        retry_after: retry_after.and_then(|v| v.trim().parse().ok()),
    }
}
