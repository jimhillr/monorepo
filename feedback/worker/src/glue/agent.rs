//! [`handle_agent_access`] and [`handle_agent_feedback`]: the agent routes
//! in a product's Worker.

use feedback_model::agent_view::AgentItem;
use feedback_model::{
    AccessAsk, AccessPoll, AccessStarted, AccessState, CODE_TTL_MS, POLL_SECONDS, access_code,
    utc_from_ms,
};
use product_db::ProductDb;
use worker::{Env, Request, Response, Result};

use super::{answer, json, now_ms, random_bytes, refused};
use crate::agent::read::{self, Found, ReadAsk, Window};
use crate::agent::{self, Access, AgentConfig, GrantRow, PollStep, RequestRow};
use crate::row_id;
use crate::support::{ReplyRow, hash_secret};

/// Answers a request to [`ASK_PATH`](crate::agent::ASK_PATH) or
/// [`POLL_PATH`](crate::agent::POLL_PATH): checks it, rate-limits it with
/// the product's own binding (keyed by the address, which is never
/// stored), then keeps the request, or answers what the admin decided.
/// Mount it in the product's `fetch` for both paths. It needs no sign-in:
/// nothing is granted until the product's admin approves in the app.
///
/// # Errors
/// Only when the Worker can't build a response.
pub async fn handle_agent_access(
    mut req: Request,
    env: &Env,
    config: &AgentConfig,
) -> Result<Response> {
    let method = req.method().to_string();
    let url = req.url()?;
    let origin = url.origin().ascii_serialization();
    let headers = req.headers().clone();
    let header = |name: &str| headers.get(name).ok().flatten();
    let body = if method == "POST" {
        req.bytes().await?
    } else {
        Vec::new()
    };
    let address = header("cf-connecting-ip").unwrap_or_default();
    match url.path() {
        agent::ASK_PATH => match agent::check_ask(config, &method, &origin, header, &body) {
            Access::Refuse { status, message } => answer(status, &message),
            Access::Drop => answer(202, "not kept: synthetic"),
            Access::Act(_) if !allowed(env, config, "ask", &address).await? => {
                answer(429, "too many requests, try again in a minute")
            }
            Access::Act(ask) => start(env, config, &origin, &ask).await,
        },
        agent::POLL_PATH => match agent::check_poll(&method, &origin, header, &body) {
            Access::Refuse { status, message } => answer(status, &message),
            Access::Drop => answer(202, "not read: synthetic"),
            Access::Act(_) if !allowed(env, config, "poll", &address).await? => {
                answer(429, "too many polls, wait a minute")
            }
            Access::Act(poll) => polled(env, &poll).await,
        },
        _ => answer(404, "no such route"),
    }
}

/// Why a read wasn't answered.
enum ReadProblem {
    /// The status and words to answer with.
    Refused(u16, &'static str),
    Database(product_db::Error),
    /// An item broke its view's rules, so nothing was answered.
    Unsafe(feedback_model::Error),
}

impl From<(u16, &'static str)> for ReadProblem {
    fn from((status, words): (u16, &'static str)) -> Self {
        Self::Refused(status, words)
    }
}

impl From<product_db::Error> for ReadProblem {
    fn from(error: product_db::Error) -> Self {
        Self::Database(error)
    }
}

impl From<feedback_model::Error> for ReadProblem {
    fn from(error: feedback_model::Error) -> Self {
        Self::Unsafe(error)
    }
}

/// The product's own kinds of feedback for an agent, already in their
/// agent-safe views.
#[derive(Default)]
pub struct OwnItems {
    pub items: Vec<AgentItem>,
    /// Whether the product's queries left older items out.
    pub cut: bool,
}

/// Why a product's own kinds couldn't be read.
pub enum OwnProblem {
    Database(product_db::Error),
    Unsafe(feedback_model::Error),
}

impl From<product_db::Error> for OwnProblem {
    fn from(error: product_db::Error) -> Self {
        Self::Database(error)
    }
}

impl From<feedback_model::Error> for OwnProblem {
    fn from(error: feedback_model::Error) -> Self {
        Self::Unsafe(error)
    }
}

impl From<OwnProblem> for ReadProblem {
    fn from(problem: OwnProblem) -> Self {
        match problem {
            OwnProblem::Database(error) => Self::Database(error),
            OwnProblem::Unsafe(error) => Self::Unsafe(error),
        }
    }
}

/// Answers a request to [`READ_PATH`](crate::agent::read::READ_PATH):
/// rate-limits it, finds its token's grant, and answers a page of what the
/// admin approved, in agent-safe views only. It never writes. Mount it in
/// the product's `fetch` for that path.
///
/// `own` reads the product's own kinds of feedback for the [`Window`]; it
/// runs only with a live grant. A product without any passes
/// `async |_, _| Ok(OwnItems::default())`.
///
/// # Errors
/// Only when the Worker can't build a response.
pub async fn handle_agent_feedback(
    req: Request,
    env: &Env,
    config: &AgentConfig,
    own: impl AsyncFnOnce(&ProductDb, &Window) -> std::result::Result<OwnItems, OwnProblem>,
) -> Result<Response> {
    let url = req.url()?;
    let origin = url.origin().ascii_serialization();
    let headers = req.headers().clone();
    let header = |name: &str| headers.get(name).ok().flatten();
    let checked = read::check_read(
        req.method().as_ref(),
        &origin,
        header,
        url.query().unwrap_or_default(),
    );
    let (token, ask) = match checked {
        Ok(checked) => checked,
        Err((status, words)) => return answer(status, words),
    };
    let address = header("cf-connecting-ip").unwrap_or_default();
    if !allowed(env, config, "read", &address).await? {
        return answer(429, "too many reads, wait a minute");
    }
    match read_page(env, config, &token, &ask, own).await {
        Ok(page) => json(200, &page),
        Err(ReadProblem::Refused(status, words)) => answer(status, words),
        Err(ReadProblem::Database(error)) => refused(&error),
        Err(ReadProblem::Unsafe(error)) => {
            // The error names a field, never its value.
            worker::console_error!("feedback_worker: not agent-safe: {error}");
            answer(500, "an item isn't safe to show, so nothing is")
        }
    }
}

async fn read_page(
    env: &Env,
    config: &AgentConfig,
    token: &str,
    ask: &ReadAsk,
    own: impl AsyncFnOnce(&ProductDb, &Window) -> std::result::Result<OwnItems, OwnProblem>,
) -> std::result::Result<feedback_model::agent_view::AgentFeedback, ReadProblem> {
    let db = ProductDb::open(env)?;
    let grant = db.first::<GrantRow>(&agent::find_token(token)).await?;
    let window = read::window(grant.as_ref(), ask, now_ms())?;
    let mut found = Found::default();
    if window.wants("form") {
        found.form(db.all(&read::form_rows(window.since)).await?)?;
    }
    if window.wants("support") {
        let rows = db.all(&read::support_rows(window.since)).await?;
        let replies: Vec<ReplyRow> = db.all(&read::reply_rows(window.since)).await?;
        found.support(rows, &replies)?;
    }
    let own = own(&db, &window).await?;
    found.add(own.items, own.cut);
    Ok(found.page(config, &window, ask)?)
}

/// The retention sweep for a product's daily scheduled handler: deletes
/// requests a day after they were made and grants a day after they ended.
///
/// # Errors
/// The database's error.
pub async fn sweep_agent_access(env: &Env) -> std::result::Result<(), product_db::Error> {
    ProductDb::open(env)?.write(&agent::sweep(now_ms())).await
}

/// Asks and polls are counted apart, and apart from the feedback form when
/// it shares the binding, so waiting for the admin never blocks an ask.
async fn allowed(env: &Env, config: &AgentConfig, route: &str, address: &str) -> Result<bool> {
    let key = format!("agent-{route}:{address}");
    Ok(env.rate_limiter(config.limiter)?.limit(key).await?.success)
}

async fn start(env: &Env, config: &AgentConfig, origin: &str, ask: &AccessAsk) -> Result<Response> {
    let (Some(code), Some(secret)) = (random_bytes(), random_bytes()) else {
        return answer(500, "that couldn't be done");
    };
    let code = access_code(&code);
    let secret = row_id(&secret);
    let now = now_ms();
    let row = agent::ask_insert(config, ask, &code, &hash_secret(&secret), now);
    let kept = match ProductDb::open(env) {
        Ok(db) => db.write(&[row.into()]).await,
        Err(error) => Err(error),
    };
    match kept {
        Ok(()) => json(
            201,
            &AccessStarted {
                approve_link: agent::approve_link(config, origin, &code),
                code,
                secret,
                expires_at: utc_from_ms(now + CODE_TTL_MS),
                poll_seconds: POLL_SECONDS,
            },
        ),
        Err(error) => refused(&error),
    }
}

async fn polled(env: &Env, poll: &AccessPoll) -> Result<Response> {
    let state = match ProductDb::open(env) {
        Ok(db) => poll_state(&db, poll).await,
        Err(error) => Err(error),
    };
    match state {
        Ok(Some(state)) => json(200, &state),
        // A missing request and a wrong secret look the same.
        Ok(None) => answer(404, "no request with that code"),
        Err(error) => refused(&error),
    }
}

/// Where the request stands, or `None` when there is none with that code
/// and secret.
async fn poll_state(
    db: &ProductDb,
    poll: &AccessPoll,
) -> std::result::Result<Option<AccessState>, product_db::Error> {
    let request = db
        .first::<RequestRow>(&agent::find_request(&poll.code))
        .await?;
    let Some(request) = request.filter(|request| request.is_held_by(&poll.secret)) else {
        return Ok(None);
    };
    let find_grant = agent::find_grant(&poll.code);
    let grant = db.first::<GrantRow>(&find_grant).await?;
    if let PollStep::Answer(state) = agent::poll_step(&request, grant.as_ref(), now_ms()) {
        return Ok(Some(state));
    }
    let Some(token) = random_bytes().map(|bytes| row_id(&bytes)) else {
        return Err(product_db::Error::Database {
            message: "no random bytes for a token".to_owned(),
        });
    };
    let hash = hash_secret(&token);
    db.write(&[agent::collect(&poll.code, &hash, now_ms()).into()])
        .await?;
    let grant = db.first::<GrantRow>(&find_grant).await?;
    Ok(Some(agent::collected(grant.as_ref(), &token, now_ms())))
}
