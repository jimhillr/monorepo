//! The Worker: `/api/*` and the health paths, and the hourly refresh.
//! Everything else is the app's own files, which Cloudflare serves without
//! running this (`run_worker_first` in `wrangler.toml`).

use auth_sdk_account::product::OwnedTables;
use auth_sdk_token_check::{Policy, Rejection};
use cued_catalog::{NoAnswer, Request as SourceRequest, Response as SourceResponse, Transport};
use cued_wire::DAY_HEADER;
use product_db::{Op, ProductDb, Select};
use serde::de::IgnoredAny;
use worker::{
    AbortSignal, Context, Env, Fetch, Headers, Method, Request, RequestInit, Response, Result,
    ScheduleContext, ScheduledEvent, console_error, console_log, event,
};

use crate::app::{Answer, App, Asked, Fault, hex};
use crate::health::{self, Deployed, Probe};
use crate::tables::{OWNED, PACES};

/// The longest body any request has: a mark is under 100 bytes.
const LONGEST_BODY: usize = 4096;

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
    let day = header(&req, DAY_HEADER);
    let path = req.path();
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
    // A count that couldn't be kept is no reason to fail what was asked.
    if let Err(fault) = app.close().await {
        console_error!("the count of source requests: {}", fault.for_log());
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

impl Transport for Sources {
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
