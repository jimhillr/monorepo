//! The Workers runtime side: requests in, pages out, Stripe through `fetch`.

use std::sync::Once;

use pay_core::{
    CheckoutRedirect, HttpRequest, HttpResponse, Method as PayMethod, Placement, Seat, SeatError,
    SecretKey, Transport, TransportError,
};
use pay_gate::client::Client;
use pay_stripe::StripeSeat;
use worker::{
    AnalyticsEngineDataPointBuilder, Context, Date, Env, Fetch, Headers, Method, Request,
    RequestInit, Response, Result, event,
};

use crate::catalog::{Catalog, Seats};
use crate::go::{self, Go, GoError, MAX_BODY};
use crate::pages::{self, Open, Site};
use crate::privacy::Manifest;
use crate::routes::{self, Route, SECURITY_HEADERS};

/// A key problem is logged once per isolate, not on every request. Editing
/// the secret starts new isolates, so a new problem is logged again.
static KEY_PROBLEM_LOGGED: Once = Once::new();

/// Sends the Stripe seat's requests with the Worker's `fetch`.
struct WorkerFetch;

impl Transport for WorkerFetch {
    #[expect(
        clippy::disallowed_methods,
        reason = "sends the Stripe seat's requests with the Worker's fetch"
    )]
    async fn send(
        &self,
        request: HttpRequest,
    ) -> std::result::Result<HttpResponse, TransportError> {
        let fail = |e: worker::Error| TransportError(e.to_string());
        let headers = Headers::new();
        for (name, value) in &request.headers {
            headers.set(name, value).map_err(fail)?;
        }
        let mut init = RequestInit::new();
        init.with_headers(headers);
        match request.method {
            PayMethod::Get => init.with_method(Method::Get),
            PayMethod::Post => init
                .with_method(Method::Post)
                .with_body(Some(request.body.clone().into())),
        };
        let req = Request::new_with_init(&request.url, &init).map_err(fail)?;
        let mut res = Fetch::Request(req).send().await.map_err(fail)?;
        Ok(HttpResponse {
            status: res.status_code(),
            body: res.text().await.map_err(fail)?,
        })
    }
}

fn headers(content_type: &str, cache: &str) -> Result<Headers> {
    let h = Headers::new();
    for (name, value) in SECURITY_HEADERS {
        h.set(name, value)?;
    }
    h.set("Content-Type", content_type)?;
    h.set("Cache-Control", cache)?;
    Ok(h)
}

fn html(body: String, status: u16) -> Result<Response> {
    let cache = if status == 200 {
        "public, max-age=300"
    } else {
        "no-store"
    };
    Ok(Response::ok(body)?
        .with_status(status)
        .with_headers(headers("text/html; charset=utf-8", cache)?))
}

fn text(body: String, status: u16) -> Result<Response> {
    Ok(Response::ok(body)?
        .with_status(status)
        .with_headers(headers("text/plain; charset=utf-8", "no-store")?))
}

/// One funnel count: app, event and placement, nothing about the person.
/// Best effort: a failed count never fails the page.
fn count(env: &Env, app: &str, event: &str, placement: Placement) {
    if let Ok(dataset) = env.analytics_engine("FUNNEL") {
        let _ = AnalyticsEngineDataPointBuilder::new()
            .indexes([app])
            .add_blob(event)
            .add_blob(placement.tag())
            .add_double(1.0)
            .write_to(&dataset);
    }
}

fn from_tag(req: &Request) -> Placement {
    let from = req.url().ok().and_then(|url| {
        url.query_pairs()
            .find(|(k, _)| k == "from")
            .map(|(_, v)| v.into_owned())
    });
    Placement::from_tag(from.as_deref())
}

#[event(fetch)]
async fn fetch(mut req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let origin = env
        .var("PORTAL_ORIGIN")
        .map_or_else(|_| String::new(), |v| v.to_string());
    let site = Site {
        origin: &origin,
        year: design_system_copyright::year_at(Date::now().as_millis() / 1000),
    };
    let (Ok(catalog), Ok(seats)) = (Catalog::committed(), Seats::committed()) else {
        return text("the portal's catalog is invalid".into(), 500);
    };
    let key = crate::key::portal_key(env.secret("STRIPE_PORTAL_KEY").ok().map(|s| s.to_string()));
    if let Err(problem) = &key {
        KEY_PROBLEM_LOGGED.call_once(|| worker::console_error!("{}", problem.log_line()));
    }
    let open = Open {
        taking_payments: seats.stripe_on() && key.is_ok(),
        min_cents: seats.limits.min_cents,
        max_cents: seats.limits.max_cents,
    };
    let method = req.method().to_string();
    match routes::route(&method, &req.path()) {
        Route::Index => {
            count(&env, "all", "view", from_tag(&req));
            html(pages::index(site, &catalog, from_tag(&req)), 200)
        }
        Route::App(id) => match catalog.find(&id) {
            Some(app) => {
                let placement = from_tag(&req);
                count(&env, app.id.as_str(), "view", placement);
                html(pages::app(site, app, placement, open, None), 200)
            }
            None => html(pages::not_found(site), 404),
        },
        Route::Thanks(id) => match catalog.find(&id) {
            Some(app) => html(pages::thanks(site, app), 200),
            None => html(pages::not_found(site), 404),
        },
        Route::Health => text("live\n".into(), 200),
        Route::Ready => {
            let (status, body) = routes::readyz(seats.stripe_on(), key.is_ok());
            text(body.into(), status)
        }
        Route::LlmsTxt => text(pages::llms_txt(&origin, &catalog), 200),
        Route::Sitemap => {
            let deployed_at = env.var("DEPLOY_TIME").map(|v| v.to_string()).ok();
            let xml = pages::sitemap(&origin, &catalog, deployed_at.as_deref());
            Ok(Response::ok(xml)?.with_headers(headers(
                "application/xml; charset=utf-8",
                "public, max-age=0, must-revalidate",
            )?))
        }
        Route::Privacy => match Manifest::committed() {
            Ok(manifest) => html(pages::privacy(site, &manifest), 200),
            Err(_) => text("the privacy manifest is invalid\n".into(), 500),
        },
        Route::MethodNotAllowed => text("method not allowed\n".into(), 405),
        Route::NotFound => html(pages::not_found(site), 404),
        Route::Go => {
            let client = Client::sent_by(|name| req.headers().get(name).ok().flatten());
            let limiter = env.rate_limiter("GO_LIMITER")?;
            if !limiter.limit(client.limiter_key().into()).await?.success {
                return text("too many tries; please wait a minute\n".into(), 429);
            }
            let body = req.bytes().await?;
            if body.len() > MAX_BODY {
                return text("form too large\n".into(), 413);
            }
            let body = String::from_utf8(body).unwrap_or_default();
            let go = match go::parse(&body, &catalog, seats.limits()) {
                Ok(go) => go,
                Err(GoError::UnknownApp) => return html(pages::not_found(site), 404),
                Err(GoError::Form(e)) => {
                    return html(pages::app(site, &e.app, e.placement, open, Some(&e)), 400);
                }
            };
            let Some(key) = key.ok().filter(|_| open.taking_payments) else {
                return html(pages::app(site, &go.app, go.placement, open, None), 503);
            };
            let Ok(request) = go.checkout(&origin, seats.limits()) else {
                return text("the portal's origin is not https\n".into(), 500);
            };
            let seat = StripeSeat::new(SecretKey::new(key), WorkerFetch, &version(&env));
            let checkout = seat.create_checkout(&request).await;
            to_checkout(&env, site, &go, checkout)
        }
    }
}

/// Sends the person to Stripe's checkout page, and nowhere else.
fn to_checkout(
    env: &Env,
    site: Site<'_>,
    go: &Go,
    checkout: std::result::Result<CheckoutRedirect, SeatError>,
) -> Result<Response> {
    match checkout {
        Ok(redirect) if go::is_stripe_checkout(&redirect.url) => {
            count(env, go.app.id.as_str(), "checkout", go.placement);
            let h = headers("text/plain; charset=utf-8", "no-store")?;
            h.set("Location", &redirect.url)?;
            Ok(Response::empty()?.with_status(303).with_headers(h))
        }
        Ok(_) => {
            // The address stays out of the log: it may be a live checkout.
            worker::console_error!(
                "checkout refused for {}: the address isn't Stripe's checkout page",
                go.app.id
            );
            html(pages::unavailable(site, &go.app), 502)
        }
        Err(error) => {
            // The seat's error names no key and nothing about the person.
            worker::console_error!("checkout failed for {}: {error}", go.app.id);
            html(pages::unavailable(site, &go.app), 502)
        }
    }
}

/// The deployed commit, written on each checkout for support.
fn version(env: &Env) -> String {
    env.var("DEPLOY_COMMIT")
        .map_or_else(|_| "dev".to_owned(), |v| v.to_string())
}
