//! The Worker: products' questions over service bindings, and the hourly
//! cron. It has no public address, so everything here comes from pane, which
//! only counts what is stuck, or from a product's Worker. That is trusted
//! to look up an email ([`lookup`]), and with nothing else it can't show a
//! person's own tokens for.

mod auth0;
mod lookup;
mod products;

use auth_sdk_account::wire::{Action, Ask, Refused, STUCK_PATH, Who};
use auth_sdk_token_check::{Policy, RecentSignIn, Rejection};
use product_db::{Error, ProductDb, Select, Write};
use serde::Serialize;
use serde::de::DeserializeOwned;
use worker::{
    Context, Env, Method, Request, Response, Result, ScheduleContext, ScheduledEvent,
    console_error, console_log, event,
};

use self::auth0::Auth0;
use self::products::Bound;
use crate::registry::{self, Product};
use crate::service::{AskError, Db, Service};

impl Db for ProductDb {
    async fn all<T: DeserializeOwned>(&self, query: &Select) -> std::result::Result<Vec<T>, Error> {
        ProductDb::all(self, query).await
    }

    async fn write(&self, writes: &[Write]) -> std::result::Result<(), Error> {
        ProductDb::write(self, writes).await
    }
}

/// What the Worker is set up with.
struct Parts {
    db: ProductDb,
    auth0: Auth0,
    bound: Bound,
}

impl Parts {
    fn open(env: &Env) -> std::result::Result<Self, String> {
        let products = registry::parse(&var(env, "PRODUCTS")?)?;
        Ok(Self {
            db: ProductDb::open(env).map_err(|e| e.to_string())?,
            auth0: Auth0::open(env)?,
            bound: Bound::open(env, products)?,
        })
    }

    fn service(&self) -> Service<'_, ProductDb, Auth0, Bound> {
        Service {
            db: &self.db,
            vendor: &self.auth0,
            products: &self.bound,
            now: worker::Date::now().as_millis(),
        }
    }
}

fn var(env: &Env, name: &str) -> std::result::Result<String, String> {
    env.var(name)
        .map(|v| v.to_string())
        .map_err(|_| format!("the Worker has no {name}"))
}

#[event(fetch)]
async fn fetch(mut req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let parts = match Parts::open(&env) {
        Ok(parts) => parts,
        Err(e) => return unavailable(&e),
    };
    let path = req.path();
    if path == "/v1/standing" && req.method() == Method::Post {
        let Ok(who) = req.json::<Who>().await else {
            return refuse("say whose account", 400);
        };
        return match parts.service().standing(&who.sub).await {
            Ok(current) => json(&current, 200),
            Err(e) => unavailable(&e.to_string()),
        };
    }
    if path == STUCK_PATH && req.method() == Method::Get {
        return match parts.service().stuck().await {
            Ok(stuck) => json(&stuck, 200),
            Err(e) => unavailable(&e.to_string()),
        };
    }
    if let Some(answer) = lookup::route(&mut req, &parts, &path).await {
        return answer;
    }
    let product = path
        .strip_prefix("/v1/")
        .and_then(|rest| rest.strip_suffix("/deletion"))
        .and_then(|name| parts.bound.find(name));
    match product {
        Some(product) => deletion(&mut req, &env, &parts, product).await,
        None => refuse("not found", 404),
    }
}

/// One person's own account: `GET` reads it, `POST` takes an [`Ask`].
async fn deletion(
    req: &mut Request,
    env: &Env,
    parts: &Parts,
    product: &Product,
) -> Result<Response> {
    let policy = Policy {
        issuer: match var(env, "AUTH0_ISSUER") {
            Ok(issuer) => issuer,
            Err(e) => return unavailable(&e),
        },
        audience: product.audience.clone(),
        permission: None,
    };
    let authorization = req.headers().get("Authorization")?;
    let user = match auth_sdk_token_check::check(&policy, authorization.as_deref()).await {
        Ok(user) => user,
        Err(rejection) => return reject(rejection),
    };
    let service = parts.service();
    if req.method() == Method::Get {
        return match service.state(&user.sub).await {
            Ok(state) => json(&state, 200),
            Err(e) => unavailable(&e.to_string()),
        };
    }
    let Ok(ask) = req.json::<Ask>().await else {
        return refuse("say what to do with the account", 400);
    };
    if let Err(rejection) = recent(&policy, product, &user.sub, &ask).await {
        return reject(rejection);
    }
    // Don't take an ask that Auth0 could never finish.
    if ask.action != Action::Keep && !parts.auth0.has_key() {
        return unavailable("AUTH0_ACCOUNT_CLIENT_SECRET is not set");
    }
    match service.ask(&user.sub, ask.action).await {
        Ok(state) => json(&state, 200),
        Err(AskError::TooLate) => refuse("This account is already being erased.", 409),
        Err(AskError::Database(e)) => unavailable(&e.to_string()),
    }
}

/// Whether they signed in recently enough for `ask` (PRIV-201).
async fn recent(
    policy: &Policy,
    product: &Product,
    sub: &str,
    ask: &Ask,
) -> std::result::Result<(), Rejection> {
    if !ask.action.needs_recent_sign_in() {
        return Ok(());
    }
    let id_token = ask.id_token.as_deref().ok_or(Rejection::StaleSignIn)?;
    let who = RecentSignIn {
        issuer: &policy.issuer,
        clients: &product.clients,
        sub,
    };
    auth_sdk_token_check::check_sign_in(policy, id_token, &who)
        .await
        .map(|_| ())
}

#[event(scheduled)]
async fn scheduled(_event: ScheduledEvent, env: Env, _ctx: ScheduleContext) {
    let swept = match Parts::open(&env) {
        Ok(parts) => parts.service().sweep().await.map_err(|e| e.to_string()),
        Err(e) => Err(e),
    };
    match swept {
        Ok(swept) => {
            console_log!("account sweep: looked at {}", swept.looked_at);
            for failure in swept.failures {
                console_error!("account sweep: {failure}");
            }
        }
        Err(e) => console_error!("account sweep: {e}"),
    }
}

fn reject(rejection: Rejection) -> Result<Response> {
    let body = Refused {
        error: rejection.reason().to_owned(),
        sign_in_again: rejection.status() == 401,
    };
    json(&body, rejection.status())
}

fn refuse(error: &str, status: u16) -> Result<Response> {
    let body = Refused {
        error: error.to_owned(),
        sign_in_again: false,
    };
    json(&body, status)
}

/// The log says why; the person only needs to know to try later.
fn unavailable(why: &str) -> Result<Response> {
    console_error!("account service: {why}");
    refuse(
        "Couldn't do that just now. Nothing changed; try again later.",
        503,
    )
}

fn json(body: &impl Serialize, status: u16) -> Result<Response> {
    let response = Response::from_json(body)?.with_status(status);
    response.headers().set("Cache-Control", "no-store")?;
    Ok(response)
}
