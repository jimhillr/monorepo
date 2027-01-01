//! The Worker: `/api/*` and the health paths, and the hourly refresh.
//! Everything else is the app's own files, which Cloudflare serves without
//! running this (`run_worker_first` in `wrangler.toml`).

use std::time::Duration;

use auth_sdk_account::product::{Account, OwnedTables, route};
use auth_sdk_token_check::{Policy, Rejection};
use cued_catalog::{NoAnswer, Request as SourceRequest, Response as SourceResponse};
use cued_wire::DAY_HEADER;
use cued_wire::help::PRODUCT;
use product_db::{Op, ProductDb, Select};
use serde::de::IgnoredAny;
use worker::{
    AbortSignal, Context, Delay, Env, Fetch, Headers, Method, Request, RequestInit, Response,
    Result, ScheduleContext, ScheduledEvent, console_error, console_log, event,
};

use crate::app::{Answer, App, Asked, Closing, Fault, hex};
use crate::health::{self, Deployed, Probe};
use crate::help::{self, Desk};
use crate::tables::{OWNED, PACES};

/// The longest body any request has: a mark is under 100 bytes.
const LONGEST_BODY: usize = 4096;

const TOO_FAST: &str = "That was a lot at once. Wait a minute and try again.";

/// How long a title source gets to answer.
const SOURCE_TIMEOUT_MS: u32 = 15_000;

/// Headers on every answer. It is data, never a page, so nothing may run or
/// frame it, and it is one person's, so no cache keeps it.
const HEADERS: [(&str, &str); 6] = [
    ("content-type", "application/json; charset=utf-8"),
    ("cache-control", "no-store"),
    (
        "content-security-policy",
        "default-src 'none'; frame-ancestors 'none'",
    ),
    ("x-content-type-options", "nosniff"),
    ("referrer-policy", "no-referrer"),
    ("strict-transport-security", "max-age=31536000"),
];

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let path = req.path();
    if let Some(probe) = health::probe(&path) {
        return respond(&health(&env, probe).await);
    }
    if !path.starts_with("/api/") {
        return env.assets("ASSETS")?.fetch_request(req).await;
    }
    match help::desk(&path) {
        Some(Desk::Feedback) => {
            return feedback_worker::handle_feedback(req, &env, &help::FEEDBACK).await;
        }
        Some(Desk::Support) => {
            return feedback_worker::handle_support(req, &env, &help::SUPPORT).await;
        }
        Some(Desk::Inbox) => return inbox(req, &env).await,
        None => {}
    }
    if path.starts_with(auth_sdk_account::wire::PATH) {
        return deletion(req, &env).await;
    }
    let answer = match api(req, &env).await {
        Ok(answer) => answer,
        Err(fault) => {
            console_log!("{}", fault.for_log());
            fault.answer()
        }
    };
    respond(&answer)
}

#[event(scheduled)]
async fn scheduled(_event: ScheduledEvent, env: Env, _ctx: ScheduleContext) {
    match refresh(&env).await {
        Ok(done) => console_log!("refresh: {done:?}"),
        Err(fault) => console_error!("refresh stopped: {}", fault.for_log()),
    }
    if let Err(error) = feedback_worker::sweep_feedback(&env, None).await {
        console_error!("old feedback: {error}");
    }
    if let Err(error) = feedback_worker::sweep_support(&env).await {
        console_error!("old help requests: {error}");
    }
}

/// The page's own call to delete or keep an account, and the account
/// service's call that one changed. Before the check that refuses a closed
/// account, or nobody could keep theirs.
async fn deletion(mut req: Request, env: &Env) -> Result<Response> {
    let db = match ProductDb::open(env) {
        Ok(db) => db,
        Err(error) => return respond(&Fault::from(error).answer()),
    };
    let Ok(record_id) = secret() else {
        return respond(&Answer::problem(500, "Something went wrong. Try again."));
    };
    let closing = Closing(OwnedTables {
        store: &db,
        tables: &OWNED,
        record_id: &record_id,
        now_ms: now_ms(),
    });
    match route(&mut req, &account_service(env)?, &closing).await {
        Some(response) => response,
        None => respond(&Answer::problem(404, "There is nothing here.")),
    }
}

fn account_service(env: &Env) -> Result<Account> {
    Ok(Account {
        service: env.service("ACCOUNT")?,
        product: PRODUCT.into(),
    })
}

/// Feedback and help requests, for the one account whose email is the
/// owner's. No answer from the account service means no.
async fn inbox(req: Request, env: &Env) -> Result<Response> {
    let db = match ProductDb::open(env) {
        Ok(db) => db,
        Err(error) => return respond(&Fault::from(error).answer()),
    };
    let account = match signed_in(&req, env, &db).await {
        Ok(account) => account,
        Err(rejection) => {
            return respond(&Answer::problem(rejection.status(), rejection.reason()));
        }
    };
    if !within(env, "API_LIMITER", &account).await {
        return respond(&Answer::problem(429, TOO_FAST));
    }
    let allowed = match env.secret("AUTHZ_BOOTSTRAP_ADMIN") {
        Ok(email) => {
            let (service, email) = (account_service(env)?, email.to_string());
            match service.account_with(&email).await {
                Ok(owner) => owner == Some(account),
                Err(error) => {
                    console_error!("whose inbox it is: {error}");
                    false
                }
            }
        }
        Err(_) => false,
    };
    feedback_manage::handle_staff(req, env, allowed).await
}

/// Whether `account` is within one of the limits in `wrangler.toml`. Yes
/// when nobody can say: the daily limits (src/app/limits.rs) still hold.
async fn within(env: &Env, limiter: &str, account: &str) -> bool {
    let asked = async { env.rate_limiter(limiter)?.limit(account.into()).await };
    match asked.await {
        Ok(outcome) => outcome.success,
        Err(error) => {
            console_error!("{limiter}: {error}");
            true
        }
    }
}

async fn refresh(env: &Env) -> std::result::Result<crate::app::Refreshed, Fault> {
    let db = ProductDb::open(env)?;
    let app = App::open(&db, sources(env), now_ms(), None).await?;
    let done = app.refresh().await;
    app.close().await?;
    done
}

async fn api(mut req: Request, env: &Env) -> std::result::Result<Answer, Fault> {
    let db = ProductDb::open(env)?;
    let account = match signed_in(&req, env, &db).await {
        Ok(account) => account,
        Err(rejection) => return Ok(Answer::problem(rejection.status(), rejection.reason())),
    };
    let path = req.path();
    let limiter = if path == "/api/search" {
        "SEARCH_LIMITER"
    } else {
        "API_LIMITER"
    };
    if !within(env, limiter, &account).await {
        return Ok(Answer::problem(429, TOO_FAST));
    }
    let day = header(&req, DAY_HEADER);
    let words = req.url().ok().and_then(|url| {
        let q = url.query_pairs().find(|(name, _)| name == "q");
        q.map(|(_, words)| words.into_owned())
    });
    let method = req.method();
    let body = if method == Method::Post {
        req.text().await.unwrap_or_default()
    } else {
        String::new()
    };
    if body.len() > LONGEST_BODY {
        return Ok(Answer::problem(413, "That is too long."));
    }
    let secret = secret()?;
    let asked = Asked {
        method: method.as_ref(),
        path: &path,
        words: words.as_deref(),
        body: &body,
        secret: &secret,
    };
    let app = App::open(&db, sources(env), now_ms(), day.as_deref()).await?;
    let answer = app.answer(&account, asked).await;
    // A pause that couldn't be kept is no reason to fail what was asked.
    if let Err(fault) = app.close().await {
        console_error!("a source's pause: {}", fault.for_log());
    }
    answer
}

/// The account the request's token belongs to, unless it is closed.
async fn signed_in(
    req: &Request,
    env: &Env,
    db: &ProductDb,
) -> std::result::Result<String, Rejection> {
    let issuer = env
        .var("AUTH0_ISSUER")
        .map_err(|_| Rejection::KeysUnavailable)?;
    let policy = Policy {
        issuer: issuer.to_string(),
        audience: env!("CUED_AUDIENCE").into(),
        permission: None,
    };
    let authorization = header(req, "authorization");
    let user = auth_sdk_token_check::check(&policy, authorization.as_deref()).await?;
    let owned = OwnedTables {
        store: db,
        tables: &OWNED,
        // Only a deletion is recorded under an ID, and none starts here.
        record_id: "",
        now_ms: now_ms(),
    };
    match owned.closed(&user.sub).await {
        Ok(false) => Ok(user.sub),
        Ok(true) => Err(Rejection::AccountClosed),
        Err(_) => Err(Rejection::AccountUnreadable),
    }
}

async fn health(env: &Env, probe: Probe) -> Answer {
    let database = match (probe, ProductDb::open(env)) {
        (Probe::Live, _) => true,
        (_, Err(_)) => false,
        (_, Ok(db)) => {
            let one = Select::all(&PACES).filter("id", Op::Eq, 1);
            db.all::<IgnoredAny>(&one).await.is_ok()
        }
    };
    let var = |name: &str| env.var(name).map_or_default(|value| value.to_string());
    let deployed = Deployed {
        commit: var("DEPLOY_COMMIT"),
        at: var("DEPLOY_TIME"),
    };
    let (status, body) = health::answer(probe, database, &deployed);
    Answer { status, body }
}

fn respond(answer: &Answer) -> Result<Response> {
    let headers = Headers::new();
    for (name, value) in HEADERS {
        headers.set(name, value)?;
    }
    Ok(Response::ok(answer.body.as_str())?
        .with_status(answer.status)
        .with_headers(headers))
}

fn header(req: &Request, name: &str) -> Option<String> {
    req.headers().get(name).ok().flatten()
}

fn now_ms() -> u64 {
    worker::Date::now().as_millis()
}

/// 128 random bits, as an invite link has them.
fn secret() -> std::result::Result<String, Fault> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes)
        .map_err(|_| Fault::Refused(500, "Something went wrong. Try again."))?;
    Ok(hex(&bytes))
}

fn sources(env: &Env) -> Sources {
    Sources {
        stand_in: env.var("SOURCES_STAND_IN").ok().map(|at| at.to_string()),
    }
}

/// Sends the catalog's requests with `fetch`.
struct Sources {
    /// Where the tests' recorded sources answer. Never set in
    /// `wrangler.toml`.
    stand_in: Option<String>,
}

impl crate::app::Sources for Sources {
    fn now_ms(&self) -> u64 {
        now_ms()
    }

    async fn wait(&self, ms: u64) {
        Delay::from(Duration::from_millis(ms)).await;
    }

    async fn send(&self, request: SourceRequest) -> std::result::Result<SourceResponse, NoAnswer> {
        let url = match (&self.stand_in, request.url.strip_prefix("https://")) {
            (Some(at), Some(rest)) => format!("{at}/{rest}"),
            _ => request.url,
        };
        send(&url, &request.headers)
            .await
            .map_err(|error| NoAnswer(error.to_string()))
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "asks TVmaze or Wikidata, at an address the catalog wrote"
)]
async fn send(url: &str, wanted: &[(&'static str, String)]) -> Result<SourceResponse> {
    let headers = Headers::new();
    for (name, value) in wanted {
        headers.set(name, value)?;
    }
    let mut init = RequestInit::new();
    init.with_method(Method::Get).with_headers(headers);
    let request = Request::new_with_init(url, &init)?;
    let deadline = AbortSignal::from(web_sys::AbortSignal::timeout_with_u32(SOURCE_TIMEOUT_MS));
    let mut response = Fetch::Request(request).send_with_signal(&deadline).await?;
    Ok(SourceResponse {
        status: response.status_code(),
        retry_after: response.headers().get("retry-after")?,
        body: response.text().await?,
    })
}
