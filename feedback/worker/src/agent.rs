//! Agent access grants ([feedback decision 0001](../../docs/decisions/0001-two-kinds-of-feedback-and-the-agent-read-api.md)
//! item 4): an agent asks, the product's admin approves in the product's
//! app, and the agent's poll returns a read-only token for one hour.
//!
//! - [`check_ask`] and [`check_poll`] decide what to do with a request to
//!   [`ASK_PATH`] or [`POLL_PATH`], with no Workers types.
//! - [`AGENT_REQUESTS`] and [`AGENT_GRANTS`] are the tables, in the
//!   product's own database. They keep only hashes of the poll secret and
//!   the token. What the admin is shown (the kinds and since when) is kept
//!   on the row, so a later deploy can't widen what they approved.
//! - The admin's page (`feedback_manage`) reads [`find_request`] and
//!   [`live_grants`], and writes [`decide`], [`grant`] and [`revoke`].
//! - The token is made at the agent's first poll after Approve
//!   ([`poll_step`], [`collect`]) and handed out once.
//! - [`read`] is the route that serves agents: it finds the grant with
//!   [`bearer`] and [`find_token`], and serves it only while
//!   [`GrantRow::is_live`].

use feedback_model::{
    ACCESS_KEPT_MS, AccessAsk, AccessPoll, AccessState, CODE_TTL_MS, GRANT_TTL_MS, MAX_ACCESS_BODY,
    is_key,
};
use product_db::{Column, Delete, Index, Insert, Kind, Op, Order, Select, Table, Update, Write};
use serde::Deserialize;

use crate::support::{hash_secret, secret_matches};
use crate::{front_door, is_synthetic};

pub mod read;

/// Where a product mounts the route an agent asks for access on.
pub const ASK_PATH: &str = "/api/agent/access";

/// Where the agent learns what the admin decided.
pub const POLL_PATH: &str = "/api/agent/access/poll";

/// The most live grants the admin's page lists.
pub const LIVE_PAGE: u32 = 100;

const DAY_MS: i64 = 24 * 60 * 60 * 1000;

/// What a product tells the agent access routes about itself.
#[derive(Debug, Clone, Copy)]
pub struct AgentConfig {
    /// The product's own name; an ask naming another product is refused
    /// (FDBK-011).
    pub product: &'static str,
    /// The kinds of feedback a grant unlocks, as short ids such as `form`
    /// and `support`, with no commas.
    pub kinds: &'static [&'static str],
    /// How many days back a grant reads.
    pub since_days: u32,
    /// The product's ranked roles, such as `("expert", 1)` and
    /// `("user", 9)`. Agents handle lower numbers first; a role that isn't
    /// here ranks last.
    pub roles: &'static [(&'static str, u32)],
    /// The path of the **Agent access** page in the product's app, such as
    /// `/manage/agent-access`; the code is added after a `/`.
    pub approve_path: &'static str,
    /// The name of the product's own rate-limit binding in its
    /// `wrangler.toml` (the feedback route's binding can be shared).
    pub limiter: &'static str,
}

/// Access agents asked for, kept 1 day.
pub static AGENT_REQUESTS: Table = Table {
    name: "agent_requests",
    columns: &[
        Column::new("code", Kind::Text),
        Column::new("secret_hash", Kind::Text),
        Column::new("reason", Kind::Text),
        Column::new("kinds", Kind::Text),
        Column::new("since", Kind::Integer),
        Column::new("state", Kind::Text),
        Column::new("created_at", Kind::Integer),
        Column::new("expires_at", Kind::Integer),
    ],
    key: &["code"],
    indexes: &[],
};

/// Access the admin approved, one row a request, kept 1 day after it ends.
pub static AGENT_GRANTS: Table = Table {
    name: "agent_grants",
    columns: &[
        Column::new("code", Kind::Text),
        // Null until the agent collects its token.
        Column::optional("token_hash", Kind::Text),
        Column::new("reason", Kind::Text),
        Column::new("kinds", Kind::Text),
        Column::new("since", Kind::Integer),
        Column::new("approved_at", Kind::Integer),
        Column::new("expires_at", Kind::Integer),
        Column::optional("revoked_at", Kind::Integer),
    ],
    key: &["code"],
    indexes: &[Index {
        name: "agent_grants_by_token",
        columns: &["token_hash"],
    }],
};

/// The SQL a product commits as a D1 migration for both tables.
///
/// # Errors
/// Never for these tables; the type is `product_db`'s.
pub fn migration() -> Result<String, product_db::Error> {
    product_db::migration(&[&AGENT_REQUESTS, &AGENT_GRANTS])
}

/// What to do with a request to one of the agent access routes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Access<T> {
    /// Answer with this status and short text, and keep nothing.
    Refuse { status: u16, message: String },
    /// Valid synthetic traffic: answer 202 and keep or read nothing.
    Drop,
    /// Rate-limit, then act on it.
    Act(T),
}

impl<T> Access<T> {
    fn refuse(status: u16, message: &str) -> Self {
        Access::Refuse {
            status,
            message: message.to_owned(),
        }
    }
}

/// Decides what to do with a request to [`ASK_PATH`]. An agent isn't a
/// browser, so it sends no `Origin`; a page on another site does and is
/// refused.
#[must_use]
pub fn check_ask(
    config: &AgentConfig,
    method: &str,
    origin: &str,
    header: impl Fn(&str) -> Option<String>,
    body: &[u8],
) -> Access<AccessAsk> {
    let body = match front_door(method, origin, &header, body, MAX_ACCESS_BODY) {
        Ok(body) => body,
        Err((status, message)) => return Access::refuse(status, message),
    };
    let ask = match AccessAsk::parse(body) {
        Ok(ask) => ask,
        Err(error) => return Access::refuse(400, &error.to_string()),
    };
    if ask.product != config.product {
        return Access::refuse(400, "the request is for another product");
    }
    if is_synthetic(&header) {
        return Access::Drop;
    }
    Access::Act(ask)
}

/// Decides what to do with a request to [`POLL_PATH`].
#[must_use]
pub fn check_poll(
    method: &str,
    origin: &str,
    header: impl Fn(&str) -> Option<String>,
    body: &[u8],
) -> Access<AccessPoll> {
    let body = match front_door(method, origin, &header, body, MAX_ACCESS_BODY) {
        Ok(body) => body,
        Err((status, message)) => return Access::refuse(status, message),
    };
    match AccessPoll::parse(body) {
        Ok(_) if is_synthetic(&header) => Access::Drop,
        Ok(poll) => Access::Act(poll),
        Err(error) => Access::refuse(400, &error.to_string()),
    }
}

/// The approve link for `code` on the product's own origin.
#[must_use]
pub fn approve_link(config: &AgentConfig, origin: &str, code: &str) -> String {
    format!("{origin}{}/{code}", config.approve_path)
}

/// The row an ask becomes, with its `code` and the hash of its poll
/// secret. No address is stored.
#[must_use]
pub fn ask_insert(
    config: &AgentConfig,
    ask: &AccessAsk,
    code: &str,
    secret_hash: &str,
    now_ms: i64,
) -> Insert {
    Insert::row(&AGENT_REQUESTS)
        .value("code", code)
        .value("secret_hash", secret_hash)
        .value("reason", ask.reason.as_str())
        .value("kinds", config.kinds.join(","))
        .value("since", now_ms - i64::from(config.since_days) * DAY_MS)
        .value("state", Decision::PENDING)
        .value("created_at", now_ms)
        .value("expires_at", now_ms + CODE_TTL_MS)
}

/// What the admin decides about a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Approved,
    Denied,
}

impl Decision {
    const PENDING: &str = "pending";

    /// The value kept in the database.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Decision::Approved => "approved",
            Decision::Denied => "denied",
        }
    }
}

/// A request as the database keeps it, read by its code.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RequestRow {
    pub code: String,
    pub secret_hash: String,
    pub reason: String,
    pub kinds: String,
    pub since: i64,
    pub state: String,
    pub created_at: i64,
    pub expires_at: i64,
}

impl RequestRow {
    /// Whether the admin can still decide it.
    #[must_use]
    pub fn is_waiting(&self, now_ms: i64) -> bool {
        self.state == Decision::PENDING && now_ms < self.expires_at
    }

    /// Whether the admin decided `decision`.
    #[must_use]
    pub fn is(&self, decision: Decision) -> bool {
        self.state == decision.as_str()
    }

    /// Whether `secret` is the one its agent holds.
    #[must_use]
    pub fn is_held_by(&self, secret: &str) -> bool {
        secret_matches(&self.secret_hash, secret)
    }
}

/// A grant as the database keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct GrantRow {
    pub code: String,
    pub token_hash: Option<String>,
    pub reason: String,
    pub kinds: String,
    pub since: i64,
    pub approved_at: i64,
    pub expires_at: i64,
    pub revoked_at: Option<i64>,
}

impl GrantRow {
    /// Whether it still lets its agent read: not revoked and within its
    /// hour.
    #[must_use]
    pub fn is_live(&self, now_ms: i64) -> bool {
        self.revoked_at.is_none() && now_ms < self.expires_at
    }
}

/// The ids in a row's `kinds`.
#[must_use]
pub fn kinds_of(kinds: &str) -> Vec<String> {
    kinds
        .split(',')
        .filter(|kind| !kind.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The request with `code`.
#[must_use]
pub fn find_request(code: &str) -> Select {
    Select::all(&AGENT_REQUESTS)
        .filter("code", Op::Eq, code)
        .limit(1)
}

/// The grant for the request with `code`.
#[must_use]
pub fn find_grant(code: &str) -> Select {
    Select::all(&AGENT_GRANTS)
        .filter("code", Op::Eq, code)
        .limit(1)
}

/// Records the admin's decision on a request that is still waiting. It
/// changes nothing once someone decided or the code expired, so read the
/// request again to learn which decision stands.
#[must_use]
pub fn decide(code: &str, decision: Decision, now_ms: i64) -> Update {
    Update::rows(&AGENT_REQUESTS)
        .set("state", decision.as_str())
        .filter("code", Op::Eq, code)
        .filter("state", Op::Eq, Decision::PENDING)
        .filter("expires_at", Op::Gt, now_ms)
}

/// The grant an approved request becomes, for one hour from now, with
/// exactly what the request showed the admin. A second one for the same
/// request changes nothing.
#[must_use]
pub fn grant(request: &RequestRow, now_ms: i64) -> Insert {
    Insert::row(&AGENT_GRANTS)
        .value("code", request.code.as_str())
        .value("reason", request.reason.as_str())
        .value("kinds", request.kinds.as_str())
        .value("since", request.since)
        .value("approved_at", now_ms)
        .value("expires_at", now_ms + GRANT_TTL_MS)
        .or_update(&[])
}

/// What a poll with the right secret gets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PollStep {
    /// Answer this.
    Answer(AccessState),
    /// Approved and not collected: make a token, [`collect`] it, read the
    /// grant again and answer [`collected`].
    Collect,
}

/// What a poll on `request` gets now, given its `grant` if it has one.
#[must_use]
pub fn poll_step(request: &RequestRow, grant: Option<&GrantRow>, now_ms: i64) -> PollStep {
    if request.is(Decision::Denied) {
        return PollStep::Answer(AccessState::Denied);
    }
    match grant.filter(|_| request.is(Decision::Approved)) {
        Some(grant) if grant.revoked_at.is_some() => PollStep::Answer(AccessState::Denied),
        Some(grant) if grant.is_live(now_ms) && grant.token_hash.is_none() => PollStep::Collect,
        // Not decided, or approved a moment ago and the grant isn't in yet.
        None if now_ms < request.expires_at => PollStep::Answer(AccessState::Pending),
        _ => PollStep::Answer(AccessState::Expired),
    }
}

/// Gives the grant for `code` its token's hash, once: it changes nothing
/// when another poll was first, or the grant ended meanwhile.
#[must_use]
pub fn collect(code: &str, token_hash: &str, now_ms: i64) -> Update {
    Update::rows(&AGENT_GRANTS)
        .set("token_hash", token_hash)
        .filter("code", Op::Eq, code)
        .filter("token_hash", Op::IsNull, "")
        .filter("revoked_at", Op::IsNull, "")
        .filter("expires_at", Op::Gt, now_ms)
}

/// What the poll that made `token` answers, from the grant read after
/// [`collect`]: the token only if the grant took it.
#[must_use]
pub fn collected(grant: Option<&GrantRow>, token: &str, now_ms: i64) -> AccessState {
    match grant {
        Some(grant)
            if grant.is_live(now_ms)
                && grant
                    .token_hash
                    .as_deref()
                    .is_some_and(|hash| secret_matches(hash, token)) =>
        {
            AccessState::Granted {
                token: token.to_owned(),
                expires_at: feedback_model::utc_from_ms(grant.expires_at),
            }
        }
        _ => AccessState::Expired,
    }
}

/// Grants that still let an agent read, newest first, without their
/// token's hash.
#[must_use]
pub fn live_grants(now_ms: i64) -> Select {
    Select::all(&AGENT_GRANTS)
        .columns(&[
            "code",
            "reason",
            "kinds",
            "since",
            "approved_at",
            "expires_at",
        ])
        .filter("revoked_at", Op::IsNull, "")
        .filter("expires_at", Op::Gt, now_ms)
        .order_by("approved_at", Order::Desc)
        .limit(LIVE_PAGE)
}

/// Ends the grant for `code` now.
#[must_use]
pub fn revoke(code: &str, now_ms: i64) -> Update {
    Update::rows(&AGENT_GRANTS)
        .set("revoked_at", now_ms)
        .filter("code", Op::Eq, code)
        .filter("revoked_at", Op::IsNull, "")
}

/// The token in an `Authorization: Bearer <token>` header, when it is
/// shaped like one of ours.
#[must_use]
pub fn bearer(header: impl Fn(&str) -> Option<String>) -> Option<String> {
    let value = header("authorization")?;
    let (scheme, token) = value.trim().split_once(' ')?;
    let token = token.trim();
    (scheme.eq_ignore_ascii_case("bearer") && is_key(token)).then(|| token.to_owned())
}

/// The grant whose token this is. Serve it only while
/// [`GrantRow::is_live`].
#[must_use]
pub fn find_token(token: &str) -> Select {
    Select::all(&AGENT_GRANTS)
        .filter("token_hash", Op::Eq, hash_secret(token))
        .limit(1)
}

/// Retention: deletes requests a day after they were made and grants a day
/// after they ended.
#[must_use]
pub fn sweep(now_ms: i64) -> Vec<Write> {
    let before = now_ms - ACCESS_KEPT_MS;
    vec![
        Delete::rows(&AGENT_REQUESTS)
            .filter("created_at", Op::Lt, before)
            .into(),
        Delete::rows(&AGENT_GRANTS)
            .filter("expires_at", Op::Lt, before)
            .into(),
    ]
}

#[cfg(test)]
mod tests;
