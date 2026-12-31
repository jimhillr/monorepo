//! `jimhillr-blue-eel-api`: Blue Eel's API Worker, at `api.blue-eel.jimhillr.com`.
//! Its pages, the experts' included, are all in Blue Eel (standards
//! decision 0044), which calls it from its own origin (`LEARNER_ORIGINS`).
//! Since user feedback phase 6 it also serves Blue Eel itself on
//! `blue-eel.jimhillr.com`: Workers static assets hold Blue Eel's built
//! site, and `run_worker_first` in `wrangler.toml` sends only `/api/*`,
//! `/support/*` and the status paths here. The help desk ([`help_desk`]:
//! Send feedback, Ask for help and the admin's inboxes) is the shared
//! feedback crates'. Every other route but health checks two things, in
//! order:
//!
//! 1. **Who:** the adult's Auth0 access token, with the shared
//!    `auth_sdk_token_check` crate: its RS256 signature against the
//!    tenant's published keys, the issuer, the audience and its lifetime.
//!    Blue Eel keeps no role or permission in Auth0, so the policy names
//!    none.
//! 2. **What they may do:** [`access`], from `../authz/schema.zed` and the
//!    admins and domain experts in Blue Eel's own D1 database,
//!    `jimhillr-blue-eel` (sparkhill decision 0002, `auth_sdk` decisions
//!    0002 and 0006).
//!
//! This check, not the app's pages, is what keeps everyone else out. The
//! routes are in [`api`], plain Rust; this file only connects them to the
//! Workers runtime.

pub mod access;
pub mod account;
pub mod agent;
pub mod agreements;
pub mod api;
pub mod asks;
pub mod attention;
pub mod closing;
pub mod feedback;
pub mod flags;
pub mod grants;
pub mod guard;
pub mod guardians;
pub mod health;
pub mod help_desk;
pub mod lookup;
pub mod persona;
pub mod programs;
pub mod progress;
pub mod questions;
pub mod retention;
pub mod scorecard;
pub mod sessions;
pub mod start;
pub mod status;
pub mod tracings;
pub mod usage;
pub mod waiting;
pub mod whats_new;

#[cfg(target_arch = "wasm32")]
mod rpc;

#[cfg(target_arch = "wasm32")]
mod worker_glue {
    use crate::access::NoEmails;
    use crate::account as account_route;
    use crate::guardians::{consent::Consent, route as guardian};
    use crate::lookup::{Lookup, Why};
    use crate::{
        access, agent, api, closing, flags, grants, guard, guardians, health, help_desk, persona,
        programs, retention, sessions, status, usage, waiting,
    };
    use auth_sdk_access_ui::server as access_ui;
    use auth_sdk_account::product as account;
    use auth_sdk_authz::access::{Access, AccessError, D1Store};
    use auth_sdk_authz::flags::D1FlagStore;
    use auth_sdk_token_check::{Policy, Rejection, User};
    use base64::Engine;
    use feedback_worker::agent::read::Window;
    use feedback_worker::{OwnItems, OwnProblem};
    use product_db::ProductDb;
    use worker::{Context, Env, Headers, Request, Response, Result, event};

    #[event(fetch)]
    async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
        let path = req.path();
        let method = req.method().to_string();
        let ip = req
            .headers()
            .get(pay_gate::client::ADDRESS_HEADER)
            .ok()
            .flatten();
        if let Some(ask) = status::ask(&method, &path) {
            return status_call(&env, ask, ip.as_deref()).await;
        }
        if api::is_api(&path) && switch(&env, "RESTORING") {
            return respond(
                api::ApiResponse::error(503, "Blue Eel is being repaired; try again later"),
                &Headers::new(),
            );
        }
        if let Some(desk) = help_desk::desk(&path) {
            return help_desk_call(desk, req, &env, ip.as_deref()).await;
        }
        if let Some(post) = usage::post(&path) {
            return usage::object::posted(req, &env, post).await;
        }
        if !api::is_api(&path) {
            return page_call(req, &env, &method, &path).await;
        }
        let route = api::route(&method, &path);
        // Before any token is read (threat SPK-T16).
        if guard::signed_in(route) {
            let limiter = Binding(env.rate_limiter(guard::ADULT_LIMITER).ok());
            if let Some(refused) = guard::limit(&limiter, ip.as_deref(), false).await {
                worker::console_log!("refused a signed-in call: {}", refused.status);
                return respond(refused, &Headers::new());
            }
        }
        let mut req = match own_call(req, &env, route, &method, ip.as_deref()).await {
            Ok(answer) => return answer,
            Err(req) => req,
        };
        if route == api::Route::Preflight {
            return preflight(&req, &env);
        }
        // The experts' pages are in Blue Eel (standards decision 0044):
        // its origin gets the CORS headers, any other site's browser a 403.
        let headers = Headers::new();
        if !same_origin(&req)
            && let Some(refused) = cors(&req, &env, &headers)?
        {
            return Ok(refused);
        }
        let user = if route == api::Route::Me && method == "POST" {
            check_token(posted_token(&mut req).await.as_deref(), &env).await
        } else if route.needs_user() {
            check(&req, &env).await
        } else {
            Err(Rejection::NoToken)
        };
        if let Err(rejection) = &user
            && route.needs_user()
        {
            // The reason only, never the token.
            worker::console_log!("refused {path}: {}", rejection.reason());
        }
        // Read only for the routes that write, and only once the token passed.
        let body = if route.takes_body() && user.is_ok() {
            req.text().await.unwrap_or_default()
        } else {
            String::new()
        };
        let access = if route.needs_user() {
            load(&env).await
        } else {
            None
        };
        // Blue Eel's own database, through product_db.
        let db = if route.uses_db() && user.is_ok() {
            open_db(&env)
        } else {
            None
        };
        let now = worker::Date::now().as_millis() / 1000;
        let call = api::Call {
            route,
            method: &method,
            body: &body,
            now,
        };
        // Who the call acts as: the account, or its persona's sample
        // account on sample rows only (src/persona.rs).
        let acting = acting(&env, &user, now).await;
        tester_seen(route, db.as_ref(), acting.as_ref(), now).await;
        let db = scoped(db.as_ref(), acting.as_ref());
        let answer = match (&acting, access.as_ref()) {
            (Some(acting), Some(access)) if acting.is_persona() => {
                let stand_in = persona::stand_in(access, acting, now).await;
                api::answer(call, Ok(acting.user()), stand_in.as_ref(), db.as_ref()).await
            }
            _ => api::answer(call, user, access.as_ref(), db.as_ref()).await,
        };
        let answer = match (&acting, access.as_ref()) {
            (Some(acting), Some(access)) if route == api::Route::Me => {
                let may = access.may_use_personas(&acting.real.sub).await;
                persona::route::me(answer, acting, may)
            }
            _ => answer,
        };
        respond(answer, &headers)
    }

    /// The routes with their own switches and checks, `None` for any other.
    async fn own_call(
        req: Request,
        env: &Env,
        route: api::Route,
        method: &str,
        ip: Option<&str>,
    ) -> std::result::Result<Result<Response>, Request> {
        use api::Route;
        Ok(match route {
            Route::Deletion | Route::DeletionChanged => deletion_call(req, env, route).await,
            Route::Guardian => guardian_call(req, env, route, method).await,
            Route::Grants => grants_call(req, env, route, method).await,
            Route::Programs => programs_call(req, env, method).await,
            Route::LearnerSession => session_call(req, env, route, method).await,
            Route::Join => join_call(req, env, ip).await,
            Route::Flags | Route::CallerFlags => flags_call(req, env, route, method).await,
            Route::Personas => personas_call(req, env, method).await,
            Route::ProductHealth => health_call(&req, env).await,
            Route::Usage => usage_call(&req, env).await,
            Route::AccessEmail => access_email_call(req, env, method).await,
            Route::ExpertSummary => summary_call(env, ip).await,
            Route::AgentAdmin | Route::AgentAsk | Route::AgentRead => {
                agent_call(req, env, route).await
            }
            _ => return Err(req),
        })
    }

    /// A tester with a persona on opened their own account too.
    async fn tester_seen(
        route: api::Route,
        db: Option<&ProductDb>,
        acting: Option<&persona::Acting>,
        now: u64,
    ) {
        if route == api::Route::Me
            && let Some(acting) = acting.filter(|a| a.is_persona())
            && let Some(db) = scoped(db, None)
        {
            retention::seen(&db, &acting.real.sub, now).await;
        }
    }

    /// Whether experts or the admin are kept waiting ([`waiting`]), for
    /// the daily check: no sign-in, the status paths' per-IP limit, and one
    /// row read.
    async fn summary_call(env: &Env, ip: Option<&str>) -> Result<Response> {
        let limiter = Binding(env.rate_limiter(guard::STATUS_LIMITER).ok());
        if let Some(refused) = guard::limit(&limiter, ip, false).await {
            return respond(refused, &Headers::new());
        }
        let now = worker::Date::now().as_millis() / 1000;
        let answer = waiting::answer(open_db(env).as_ref(), now).await;
        respond(answer, &Headers::new())
    }

    /// Who a signed-in call acts as (`auth_sdk` decision 0007 item 6): its
    /// persona, if one is on, from Blue Eel's flags. `None` without a user.
    async fn acting(
        env: &Env,
        user: &std::result::Result<User, Rejection>,
        now: u64,
    ) -> Option<persona::Acting> {
        let user = user.as_ref().ok()?;
        Some(persona::acting(flag_store(env).as_ref(), user.clone(), now).await)
    }

    /// Blue Eel's database pinned to the call's rows: sample rows for a
    /// persona, real rows for everyone else, signed in or not.
    fn scoped<'a>(
        db: Option<&'a ProductDb>,
        acting: Option<&persona::Acting>,
    ) -> Option<persona::Scoped<'a, ProductDb>> {
        db.map(|db| persona::Scoped::new(db, acting.is_some_and(persona::Acting::is_persona)))
    }

    /// The user the routes see, and the answer for a persona that may not
    /// make this call ([`persona::refusal`]).
    fn as_acting(
        acting: Option<&persona::Acting>,
        user: std::result::Result<User, Rejection>,
        route: api::Route,
        method: &str,
        body: &str,
    ) -> std::result::Result<std::result::Result<User, Rejection>, api::ApiResponse> {
        let Some(acting) = acting else {
            return Ok(user);
        };
        if let Some(words) = persona::refusal(acting, route, method, body) {
            return Err(api::ApiResponse::error(403, words));
        }
        Ok(Ok(acting.user()))
    }

    /// The Personas page and the account menu's switcher (`auth_sdk`
    /// decision 0007 item 5): the admin and testers, about their own
    /// account only. From Blue Eel, with the CORS headers.
    async fn personas_call(mut req: Request, env: &Env, method: &str) -> Result<Response> {
        let headers = Headers::new();
        if !same_origin(&req)
            && let Some(refused) = cors(&req, env, &headers)?
        {
            return Ok(refused);
        }
        let user = match check(&req, env).await {
            Ok(user) => user,
            Err(rejection) => {
                worker::console_log!("refused the personas route: {}", rejection.reason());
                return respond(api::ApiResponse::refused(rejection), &headers);
            }
        };
        let body = if method == "POST" {
            req.text().await.unwrap_or_default()
        } else {
            String::new()
        };
        let (Some(access), Some(store)) = (load(env).await, flag_store(env)) else {
            return respond(api::ApiResponse::error(503, api::UNREADABLE), &headers);
        };
        let db = open_db(env);
        let now = worker::Date::now().as_millis() / 1000;
        let answer =
            persona::route::answer(&access, &store, db.as_ref(), &user.sub, method, &body, now)
                .await;
        respond(answer, &headers)
    }

    /// The hourly Cron Trigger in `wrangler.toml` (rights phase 4,
    /// [`crate::retention`]): the daily sweep in the 03:07 UTC run, then
    /// the send of waiting guardian emails while `GUARDIAN_MAIL` is on. Each run logs
    /// what it did, never who.
    #[event(scheduled)]
    async fn scheduled(event: worker::ScheduledEvent, env: Env, _ctx: worker::ScheduleContext) {
        if switch(&env, "RESTORING") {
            return;
        }
        let Some(db) = open_db(&env) else {
            return;
        };
        // Real rows only: a persona's sample rows are never swept or mailed.
        let db = persona::Scoped::new(&db, false);
        let now = worker::Date::now().as_millis() / 1000;
        // Whether anyone waits too long, for the daily check. Who the admin
        // is comes from the sealed grant: without it nothing is kept, and
        // the check says so once the last count is too old.
        if let Some(access) = load(&env).await {
            match waiting::keep(&db, |sub| access.is_sealed_admin(sub), now).await {
                Ok(summary) => worker::console_log!("waiting: {summary:?}"),
                Err(e) => worker::console_log!("waiting not counted: {e}"),
            }
        }
        if event.cron() == retention::CRON && retention::sweeps_at(now) {
            let swept = retention::sweep(&db, &db.sample(), now).await;
            worker::console_log!("retention sweep: {swept:?}");
            // Agents' asks, and grants a day after they ended.
            if let Err(e) = feedback_worker::sweep_agent_access(&env).await {
                worker::console_log!("agent access sweep stopped: {e}");
            }
            // Support requests: answered ones close after 30 days without a
            // reply, closed ones go after 12 months (user feedback phase 6).
            match feedback_worker::sweep_support(&env).await {
                Ok(deleted) => worker::console_log!("support sweep: {deleted} deleted"),
                Err(e) => worker::console_log!("support sweep stopped: {e}"),
            }
            // What people sent with Send feedback goes after 2 years
            // (PRIV-307); the privacy page never said a shorter time.
            match feedback_worker::sweep_feedback(&env, None).await {
                Ok(done) => worker::console_log!("feedback sweep: finished {done}"),
                Err(e) => worker::console_log!("feedback sweep stopped: {e}"),
            }
        }
        if event.cron() == retention::CRON && usage::totals_at(now) {
            // The 30 days that ended at midnight, not today's first minutes.
            let kept = match adults_seen(&env, now - now % retention::DAY - 1).await {
                Ok(adults) => usage::object::day_over(&env, adults)
                    .await
                    .map_err(|e| e.to_string()),
                Err(e) => Err(e),
            };
            if let Err(e) = kept {
                worker::console_log!("usage totals: {e}");
            }
        }
        if !switch(&env, "GUARDIAN_MAIL") {
            return;
        }
        let Ok(binding) = env.send_email("GUARDIAN_MAIL_SENDER") else {
            worker::console_log!("guardian mail: no send_email binding");
            return;
        };
        match retention::mail::drain(&db, &CloudflareMail(binding), &account(&env), now).await {
            Ok(drained) => worker::console_log!("guardian mail: {drained:?}"),
            Err(e) => worker::console_log!("guardian mail stopped: {e}"),
        }
    }

    /// **Delete my account** and **Keep my account** ([`closing`]): the
    /// browser's calls go to the account service, with the CORS headers,
    /// and the account service's come back over its own binding.
    async fn deletion_call(mut req: Request, env: &Env, route: api::Route) -> Result<Response> {
        let headers = Headers::new();
        if !same_origin(&req)
            && let Some(refused) = cors(&req, env, &headers)?
        {
            return Ok(refused);
        }
        let try_again = || api::ApiResponse::error(503, "try again in a minute");
        // A persona never deletes the account. A closed one has none on:
        // its check fails, and it may still be kept.
        if route == api::Route::Deletion
            && req.method() == worker::Method::Post
            && let Ok(user) = check(&req, env).await
        {
            let now = worker::Date::now().as_millis() / 1000;
            if persona::acting(flag_store(env).as_ref(), user, now)
                .await
                .is_persona()
            {
                return respond(
                    api::ApiResponse::error(403, persona::NOT_AS_PERSONA),
                    &headers,
                );
            }
        }
        let (Some(account), Some(db), Some(random)) = (account(env), open_db(env), random()) else {
            return respond(try_again(), &headers);
        };
        let record_id = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(random);
        let now = worker::Date::now().as_millis() / 1000;
        let closing = closing::Closing::new(&db, &record_id, now);
        match account::route(&mut req, &account, &closing).await {
            Some(Ok(mut answer)) => {
                let answer = api::ApiResponse {
                    status: answer.status_code(),
                    body: answer.text().await?,
                };
                respond(answer, &headers)
            }
            Some(Err(e)) => {
                worker::console_log!("account deletion: {e}");
                respond(try_again(), &headers)
            }
            None => respond(api::ApiResponse::error(404, "no such API route"), &headers),
        }
    }

    /// Cloudflare Email Service through the `send_email` binding.
    struct CloudflareMail(worker::SendEmail);

    impl retention::mail::Sender for CloudflareMail {
        async fn send(&self, mail: &retention::mail::Mail) -> bool {
            let from = worker::EmailAddress::new(retention::mail::FROM_NAME, retention::mail::FROM);
            let message = worker::SendEmailBuilder::new_with_email_address_and_str(
                &from,
                &mail.to,
                &mail.subject,
            );
            message.set_text(&mail.text);
            self.0
                .send_with_builder(&message)
                .await
                .inspect_err(|_| worker::console_log!("guardian mail: a send was refused"))
                .is_ok()
        }
    }

    /// Anything that isn't the API: an agent's approve link goes to its page
    /// in Blue Eel, and the rest is only reached if `run_worker_first`
    /// changes, so the static assets answer it as Cloudflare would.
    async fn page_call(req: Request, env: &Env, method: &str, path: &str) -> Result<Response> {
        if matches!(method, "GET" | "HEAD")
            && let Some(page) = agent::approve_page(path, &learner_origins(env))
        {
            let headers = Headers::new();
            headers.set("location", &page)?;
            headers.set("cache-control", "no-store")?;
            secure(&headers)?;
            return Ok(Response::empty()?.with_status(302).with_headers(headers));
        }
        env.assets("ASSETS")?.fetch_request(req).await
    }

    /// Blue Eel's own origins, the first the one people use.
    fn learner_origins(env: &Env) -> String {
        env.var("LEARNER_ORIGINS").map_or_default(|v| v.to_string())
    }

    /// An agent asking for access, hearing the admin's answer or reading
    /// (feedback decision 0001, [`agent`]), all by the shared
    /// `feedback_worker`, which holds each address to `AGENT_IP_LIMITER`.
    /// It reads no Auth0 token: an agent has none, and nothing is granted
    /// until the admin approves.
    async fn agent_call(req: Request, env: &Env, route: api::Route) -> Result<Response> {
        if route == api::Route::AgentAdmin {
            return agent_admin_call(req, env).await;
        }
        let response = if route == api::Route::AgentAsk {
            feedback_worker::handle_agent_access(req, env, &agent::CONFIG).await?
        } else {
            let own = async |db: &ProductDb, window: &Window| {
                // Without knowing who the admins are, their words would read
                // as an expert's: refuse.
                let unreadable = || {
                    OwnProblem::Database(product_db::Error::Database {
                        message: api::UNREADABLE.to_owned(),
                    })
                };
                let access = load(env).await.ok_or_else(unreadable)?;
                let admins = access::admins(&access).await.map_err(|_| unreadable())?;
                match agent::own(db, window, |sub| admins.contains(sub)).await {
                    Ok(own) => Ok(OwnItems {
                        items: own.items,
                        cut: own.cut,
                    }),
                    Err(agent::Problem::Database(e)) => Err(OwnProblem::Database(e)),
                    Err(agent::Problem::Unsafe(e)) => Err(OwnProblem::Unsafe(e)),
                }
            };
            feedback_worker::handle_agent_feedback(req, env, &agent::CONFIG, own).await?
        };
        secure(response.headers())?;
        Ok(response)
    }

    /// The admin's Agent access page (`feedback_manage`): what an agent
    /// asks to read, Approve, Deny and Revoke. From Blue Eel, with the CORS
    /// headers. Only `appoint`, which only the admin holds, opens it.
    async fn agent_admin_call(req: Request, env: &Env) -> Result<Response> {
        let headers = Headers::new();
        if !same_origin(&req)
            && let Some(refused) = cors(&req, env, &headers)?
        {
            return Ok(refused);
        }
        let user = match check(&req, env).await {
            Ok(user) => user,
            Err(rejection) => {
                worker::console_log!("refused the agent access page: {}", rejection.reason());
                return respond(api::ApiResponse::refused(rejection), &headers);
            }
        };
        let Some(access) = load(env).await else {
            return respond(api::ApiResponse::error(503, api::UNREADABLE), &headers);
        };
        let admin = access::permissions(&access, &user.sub).await.appoint;
        let response = feedback_manage::handle_agent_admin(req, env, admin).await?;
        for (name, value) in headers.entries() {
            response.headers().set(&name, &value)?;
        }
        secure(response.headers())?;
        Ok(response)
    }

    /// The CORS headers for Blue Eel's origin, or the 403 for any other
    /// site's browser. A request with no `Origin` gets neither.
    fn cors(req: &Request, env: &Env, headers: &Headers) -> Result<Option<Response>> {
        let origin = req.headers().get("origin").ok().flatten();
        let allowed = learner_origins(env);
        match origin.as_deref() {
            Some(origin) if allowed.split_whitespace().any(|a| a == origin) => {
                headers.set("access-control-allow-origin", origin)?;
                headers.set("vary", "origin")?;
                headers.set("access-control-allow-methods", "GET, POST")?;
                headers.set(
                    "access-control-allow-headers",
                    "authorization, content-type",
                )?;
                headers.set("access-control-max-age", "600")?;
                Ok(None)
            }
            // A browser on any other site: refused, and no CORS headers.
            Some(_) => respond(
                api::ApiResponse {
                    status: 403,
                    body: r#"{"error":"only Blue Eel may call this"}"#.into(),
                },
                headers,
            )
            .map(Some),
            None => Ok(None),
        }
    }

    /// Blue Eel starting, checking or ending a timed learner session
    /// (sparkhill decision 0006 item 4): from Blue Eel's origin, with a
    /// guardian's Auth0 token, while `GUARDIAN_SIGN_UP` is `on`.
    async fn session_call(
        mut req: Request,
        env: &Env,
        route: api::Route,
        method: &str,
    ) -> Result<Response> {
        let headers = Headers::new();
        if let Some(refused) = cors(&req, env, &headers)? {
            return Ok(refused);
        }
        let on = switch(env, "GUARDIAN_SIGN_UP");
        let user = if on {
            check(&req, env).await
        } else {
            Err(Rejection::NoToken)
        };
        if let Err(rejection) = &user
            && on
        {
            worker::console_log!("refused a learner session call: {}", rejection.reason());
        }
        let ready = on && user.is_ok();
        let body = if ready && method == "POST" {
            req.text().await.unwrap_or_default()
        } else {
            String::new()
        };
        let db = if ready { open_db(env) } else { None };
        let now = worker::Date::now().as_millis() / 1000;
        let call = api::Call {
            route,
            method,
            body: &body,
            now,
        };
        let acting = acting(env, &user, now).await;
        let user = match as_acting(acting.as_ref(), user, route, method, &body) {
            Ok(user) => user,
            Err(refused) => return respond(refused, &headers),
        };
        let db = scoped(db.as_ref(), acting.as_ref());
        let sharing = switch(env, "LEARNER_SHARING");
        // Only an educator's session asks whether sharing is on for them:
        // for their own account, which the flags and a persona are kept by.
        let teaching = match &acting {
            Some(acting) if sessions::wire::SessionAction::body_by_educator(&body) => {
                let flags = flag_store(env);
                flags::sharing_on(sharing, flags.as_ref(), &acting.real.sub, call.now).await
            }
            _ => false,
        };
        let answer =
            sessions::route::answer_session(call, user, db.as_ref(), on, sharing, teaching).await;
        respond(answer, &headers)
    }

    /// Blue Eel's browser asking before a call from Blue Eel's origin: the
    /// CORS headers, or the 403 for any other site's browser.
    fn preflight(req: &Request, env: &Env) -> Result<Response> {
        let headers = Headers::new();
        if let Some(refused) = cors(req, env, &headers)? {
            return Ok(refused);
        }
        let empty = api::ApiResponse {
            status: 204,
            body: String::new(),
        };
        respond(empty, &headers)
    }

    /// A Workers rate limiting binding, `None` when it is missing.
    struct Binding(Option<worker::RateLimiter>);

    impl guard::Limiter for Binding {
        async fn allow(&self, key: &str) -> Option<bool> {
            let limiter = self.0.as_ref()?;
            limiter.limit(key.to_owned()).await.ok().map(|o| o.success)
        }
    }
    /// Blue Eel's help desk (user feedback phase 6, [`help_desk`]): Send
    /// feedback and Ask for help through `feedback_worker`, the admin's
    /// inbox, and the page behind a support link.
    async fn help_desk_call(
        desk: help_desk::Desk,
        req: Request,
        env: &Env,
        ip: Option<&str>,
    ) -> Result<Response> {
        match desk {
            help_desk::Desk::Feedback => {
                feedback_worker::handle_feedback(req, env, &help_desk::FEEDBACK).await
            }
            help_desk::Desk::Support => {
                feedback_worker::handle_support(req, env, &help_desk::SUPPORT).await
            }
            help_desk::Desk::Staff => staff_call(req, env, ip).await,
            help_desk::Desk::SupportLink => support_page(&req, env).await,
        }
    }

    /// The admin's Support and Feedback inbox (user feedback phase 6):
    /// only from Blue Eel's own origin (no CORS), behind the signed-in
    /// per-IP limit, with an Auth0 token, and only Blue Eel's admin is
    /// staff ([`help_desk::is_staff`]); anyone else gets
    /// `feedback_manage`'s 403 before the body is read.
    async fn staff_call(req: Request, env: &Env, ip: Option<&str>) -> Result<Response> {
        let headers = Headers::new();
        if !same_origin(&req) {
            let refused = api::ApiResponse {
                status: 403,
                body: r#"{"error":"only Blue Eel's own pages may call this"}"#.into(),
            };
            return respond(refused, &headers);
        }
        let limiter = Binding(env.rate_limiter(guard::ADULT_LIMITER).ok());
        if let Some(refused) = guard::limit(&limiter, ip, false).await {
            return respond(refused, &headers);
        }
        let user = match check(&req, env).await {
            Ok(user) => user,
            Err(rejection) => {
                worker::console_log!("refused an inbox call: {}", rejection.reason());
                return respond(api::ApiResponse::refused(rejection), &headers);
            }
        };
        let allowed = match load(env).await {
            Some(access) => help_desk::is_staff(access::permissions(&access, &user.sub).await),
            None => false,
        };
        feedback_manage::handle_staff(req, env, allowed).await
    }

    /// A private link's page, `/support/<id>`: Blue Eel's prerendered
    /// `/support` page for every id, with 200 and the page headers.
    async fn support_page(req: &Request, env: &Env) -> Result<Response> {
        let mut url = req.url()?;
        url.set_path(help_desk::SUPPORT_PAGE);
        url.set_query(None);
        let page = env.assets("ASSETS")?.fetch(url.to_string(), None).await?;
        let headers = Headers::new();
        headers.set("content-type", "text/html; charset=utf-8")?;
        for (name, value) in help_desk::PAGE_HEADERS {
            headers.set(name, value)?;
        }
        Ok(page.with_headers(headers))
    }

    /// A guardian's call (sparkhill decision 0006): their Auth0 token,
    /// while `GUARDIAN_SIGN_UP` is `on`. From this app's own pages, or from
    /// Blue Eel's guardian mode (item 13) with the CORS headers.
    async fn guardian_call(
        mut req: Request,
        env: &Env,
        route: api::Route,
        method: &str,
    ) -> Result<Response> {
        let headers = Headers::new();
        if !same_origin(&req)
            && let Some(refused) = cors(&req, env, &headers)?
        {
            return Ok(refused);
        }
        let on = switch(env, "GUARDIAN_SIGN_UP");
        let user = if on {
            check(&req, env).await
        } else {
            Err(Rejection::NoToken)
        };
        if let Err(rejection) = &user
            && on
        {
            worker::console_log!("refused the guardian route: {}", rejection.reason());
        }
        let ready = on && user.is_ok();
        let body = if ready && method == "POST" {
            req.text().await.unwrap_or_default()
        } else {
            String::new()
        };
        let country = req.headers().get("cf-ipcountry").ok().flatten();
        let db = if ready { open_db(env) } else { None };
        let consent = Consent::committed()
            .inspect_err(|e| worker::console_log!("consent.toml: {e}"))
            .ok();
        // Codes and learner IDs come only from the runtime's randomness:
        // without it, nothing is made.
        let Some(random) = random() else {
            return respond(
                api::ApiResponse::error(503, "try again in a minute"),
                &headers,
            );
        };
        let now = worker::Date::now().as_millis() / 1000;
        let call = api::Call {
            route,
            method,
            body: &body,
            now,
        };
        let acting = acting(env, &user, now).await;
        let user = match as_acting(acting.as_ref(), user, route, method, &body) {
            Ok(user) => user,
            Err(refused) => return respond(refused, &headers),
        };
        let db = scoped(db.as_ref(), acting.as_ref());
        let context = guardian::Context {
            on,
            country: country.as_deref(),
            random: &random,
        };
        let answer =
            guardian::answer_guardian(call, user, consent.as_ref(), db.as_ref(), context).await;
        respond(answer, &headers)
    }

    /// Sharing a learner (sparkhill decision 0006 item 5, rights phase 3):
    /// an adult's Auth0 token, while both `LEARNER_SHARING` and
    /// `GUARDIAN_SIGN_UP` are `on`. From Blue Eel's guardian mode and the
    /// experts' pages, with the CORS headers.
    async fn grants_call(
        mut req: Request,
        env: &Env,
        route: api::Route,
        method: &str,
    ) -> Result<Response> {
        let headers = Headers::new();
        if !same_origin(&req)
            && let Some(refused) = cors(&req, env, &headers)?
        {
            return Ok(refused);
        }
        // On for everyone by the switch, or for this adult by the
        // learner_sharing flag the admin set (src/flags.rs). Without
        // either, the same 503 as before, and the token is never kept.
        let guardians_on = switch(env, "GUARDIAN_SIGN_UP");
        let checked = if guardians_on {
            check(&req, env).await
        } else {
            Err(Rejection::NoToken)
        };
        let on = match &checked {
            Ok(user) => {
                guardians_on
                    && flags::sharing_on(
                        switch(env, "LEARNER_SHARING"),
                        flag_store(env).as_ref(),
                        &user.sub,
                        worker::Date::now().as_millis() / 1000,
                    )
                    .await
            }
            Err(_) => guardians_on && switch(env, "LEARNER_SHARING"),
        };
        let user = if on { checked } else { Err(Rejection::NoToken) };
        if let Err(rejection) = &user
            && on
        {
            worker::console_log!("refused the grants route: {}", rejection.reason());
        }
        let ready = on && user.is_ok();
        let body = if ready && method == "POST" {
            req.text().await.unwrap_or_default()
        } else {
            String::new()
        };
        let db = if ready { open_db(env) } else { None };
        let access = if ready { load(env).await } else { None };
        let consent = Consent::committed()
            .inspect_err(|e| worker::console_log!("consent.toml: {e}"))
            .ok();
        let Some(random) = random() else {
            return respond(
                api::ApiResponse::error(503, "try again in a minute"),
                &headers,
            );
        };
        let now = worker::Date::now().as_millis() / 1000;
        let call = api::Call {
            route,
            method,
            body: &body,
            now,
        };
        let acting = acting(env, &user, now).await;
        let user = match as_acting(acting.as_ref(), user, route, method, &body) {
            Ok(user) => user,
            Err(refused) => return respond(refused, &headers),
        };
        let db = scoped(db.as_ref(), acting.as_ref());
        let answer = grants::route::answer_grants(
            call,
            user,
            access.as_ref(),
            consent.as_ref(),
            db.as_ref(),
            &account(env),
            on,
            &random,
        )
        .await;
        respond(answer, &headers)
    }

    /// The admin's Flags section (`/api/flags`) and anyone's own choices
    /// (`GET /v1/flags`), `auth_sdk` decision 0007. From Blue Eel, with the
    /// CORS headers. `/v1/flags` answers the defaults to a caller with no
    /// token or one that fails, and is never kept by a shared cache.
    async fn flags_call(
        mut req: Request,
        env: &Env,
        route: api::Route,
        method: &str,
    ) -> Result<Response> {
        let headers = Headers::new();
        if !same_origin(&req)
            && let Some(refused) = cors(&req, env, &headers)?
        {
            return Ok(refused);
        }
        let now = worker::Date::now().as_millis() / 1000;
        let store = flag_store(env);
        if route == api::Route::CallerFlags {
            let sub = if req.headers().has("authorization").unwrap_or(false) {
                check(&req, env).await.ok().map(|u| u.sub)
            } else {
                None
            };
            let answer = flags::for_caller(store.as_ref(), sub.as_deref(), now).await;
            let response = respond(answer, &headers)?;
            for (name, value) in auth_sdk_authz::flags::api::HEADERS {
                response.headers().set(name, value)?;
            }
            return Ok(response);
        }
        let user = match check(&req, env).await {
            Ok(user) => user,
            Err(rejection) => {
                worker::console_log!("refused the flags route: {}", rejection.reason());
                return respond(api::ApiResponse::refused(rejection), &headers);
            }
        };
        let body = if method == "POST" {
            req.text().await.unwrap_or_default()
        } else {
            String::new()
        };
        let Some(access) = load(env).await else {
            return respond(api::ApiResponse::error(503, api::UNREADABLE), &headers);
        };
        let answer = flags::admin(&access, store.as_ref(), &user.sub, method, &body, now).await;
        respond(answer, &headers)
    }

    /// How Blue Eel is doing (`GET /v1/health`), for the runway bar: anyone
    /// signed in, from Blue Eel, with the CORS headers.
    async fn health_call(req: &Request, env: &Env) -> Result<Response> {
        let headers = Headers::new();
        if !same_origin(req)
            && let Some(refused) = cors(req, env, &headers)?
        {
            return Ok(refused);
        }
        if let Err(rejection) = check(req, env).await {
            worker::console_log!("refused the health route: {}", rejection.reason());
            return respond(api::ApiResponse::refused(rejection), &headers);
        }
        let report = env.var(health::VAR).map_or_default(|v| v.to_string());
        let now = worker::Date::now().as_millis() / 1000;
        respond(health::answer(&report, now), &headers)
    }

    /// **Show current email** on the Experts page: the admin asks which
    /// email one person there signs in with now, and nothing keeps it
    /// (standards decision 0056). From Blue Eel, with the CORS headers.
    async fn access_email_call(mut req: Request, env: &Env, method: &str) -> Result<Response> {
        let headers = Headers::new();
        if !same_origin(&req)
            && let Some(refused) = cors(&req, env, &headers)?
        {
            return Ok(refused);
        }
        let user = match check(&req, env).await {
            Ok(user) => user,
            Err(rejection) => {
                worker::console_log!("refused a current email: {}", rejection.reason());
                return respond(api::ApiResponse::refused(rejection), &headers);
            }
        };
        let now = worker::Date::now().as_millis() / 1000;
        let acting = persona::acting(flag_store(env).as_ref(), user, now).await;
        if let Some(words) = persona::refusal(&acting, api::Route::AccessEmail, method, "") {
            return respond(api::ApiResponse::error(403, words), &headers);
        }
        let Some(access) = load(env).await else {
            return respond(api::ApiResponse::error(503, api::UNREADABLE), &headers);
        };
        let body = req.text().await.unwrap_or_default();
        let account = account(env);
        let find = async |sub: &str| account.email_of(sub, Why::Check).await;
        let reply = access_ui::handle_email(&access, &acting.real.sub, method, &body, find).await;
        respond(reply.into(), &headers)
    }

    /// The account service, which owns deletion and knows everyone's email
    /// now ([`crate::lookup`]); `None` without its binding.
    fn account(env: &Env) -> Option<account::Account> {
        let service = env
            .service("ACCOUNT")
            .inspect_err(|e| worker::console_log!("no account service: {e}"))
            .ok()?;
        Some(account::Account {
            service,
            product: closing::PRODUCT.to_owned(),
        })
    }

    /// How much Blue Eel is used ([`usage`]), for the admin's **Usage**
    /// page: numbers only. From Blue Eel, with the CORS headers.
    async fn usage_call(req: &Request, env: &Env) -> Result<Response> {
        let headers = Headers::new();
        if !same_origin(req)
            && let Some(refused) = cors(req, env, &headers)?
        {
            return Ok(refused);
        }
        let user = match check(req, env).await {
            Ok(user) => user,
            Err(rejection) => {
                worker::console_log!("refused the usage page: {}", rejection.reason());
                return respond(api::ApiResponse::refused(rejection), &headers);
            }
        };
        let Some(access) = load(env).await else {
            return respond(api::ApiResponse::error(503, api::UNREADABLE), &headers);
        };
        if !access::permissions(&access, &user.sub).await.appoint {
            return respond(
                api::ApiResponse::error(403, "only Blue Eel's admin sees this"),
                &headers,
            );
        }
        let now = worker::Date::now().as_millis() / 1000;
        let read = async {
            let adults = adults_seen(env, now).await?;
            let counted = usage::object::read(env).await.map_err(|e| e.to_string())?;
            Ok::<_, String>(usage::answer(&counted, adults))
        };
        let answer = match read.await {
            Ok(answer) => api::ApiResponse::json(200, &answer),
            Err(e) => {
                worker::console_log!("usage: {e}");
                api::ApiResponse::error(503, "try again in a minute")
            }
        };
        respond(answer, &headers)
    }

    /// How many signed-in adults used Blue Eel in 30 days, on real rows
    /// only, or `None` while they aren't counted.
    async fn adults_seen(env: &Env, now: u64) -> std::result::Result<Option<u32>, String> {
        if !switch(env, usage::ADULTS_SWITCH) {
            return Ok(None);
        }
        let db = open_db(env).ok_or("no database")?;
        let db = persona::Scoped::new(&db, false);
        let adults = usage::adults(&db, now).await.map_err(|e| e.to_string())?;
        Ok(Some(adults))
    }

    /// Blue Eel's flags on the `DB` binding, `None` when it is missing.
    fn flag_store(env: &Env) -> Option<auth_sdk_authz::flags::FlagService<D1FlagStore>> {
        let db = env.d1("DB").ok()?;
        let store = D1FlagStore::new(db, access::TENANT).ok()?.ending();
        flags::service(store)
    }

    /// Programs (sparkhill decision 0002 item 7): a signed-in educator's
    /// or guardian's Auth0 token, while `GUARDIAN_SIGN_UP` is `on`. From
    /// Blue Eel, with the CORS headers.
    async fn programs_call(mut req: Request, env: &Env, method: &str) -> Result<Response> {
        let headers = Headers::new();
        if !same_origin(&req)
            && let Some(refused) = cors(&req, env, &headers)?
        {
            return Ok(refused);
        }
        if !switch(env, "GUARDIAN_SIGN_UP") {
            return respond(
                api::ApiResponse::error(503, programs::PROGRAMS_OFF),
                &headers,
            );
        }
        let user = match check(&req, env).await {
            Ok(user) => user,
            Err(rejection) => {
                worker::console_log!("refused the programs route: {}", rejection.reason());
                return respond(api::ApiResponse::refused(rejection), &headers);
            }
        };
        let body = if method == "POST" {
            req.text().await.unwrap_or_default()
        } else {
            String::new()
        };
        let (Some(db), Some(random)) = (open_db(env), random()) else {
            return respond(
                api::ApiResponse::error(503, "try again in a minute"),
                &headers,
            );
        };
        let now = worker::Date::now().as_millis() / 1000;
        let acting = persona::acting(flag_store(env).as_ref(), user, now).await;
        let user = acting.user();
        let db = persona::Scoped::new(&db, acting.is_persona());
        let request = programs::Request {
            sub: &user.sub,
            verified: user.email.is_some(),
            method,
            body: &body,
            now,
            random: &random,
        };
        respond(programs::handle(&db, request).await, &headers)
    }

    /// What a code opens, for Blue Eel's `/join` page (sparkhill decision
    /// 0008 item 8): no token, so its own per-IP limit comes first, before
    /// the body or the database is read (threat SPK-T20).
    async fn join_call(mut req: Request, env: &Env, ip: Option<&str>) -> Result<Response> {
        let headers = Headers::new();
        if !same_origin(&req)
            && let Some(refused) = cors(&req, env, &headers)?
        {
            return Ok(refused);
        }
        let limiter = Binding(env.rate_limiter(guardians::join::JOIN_LIMITER).ok());
        if let Some(refused) = guard::limit(&limiter, ip, false).await {
            worker::console_log!("refused a join call: {}", refused.status);
            return respond(refused, &headers);
        }
        let on = switch(env, "GUARDIAN_SIGN_UP");
        let body = if on {
            req.text().await.unwrap_or_default()
        } else {
            String::new()
        };
        let db = if on { open_db(env) } else { None };
        let now = worker::Date::now().as_millis() / 1000;
        let db = scoped(db.as_ref(), None);
        let answer = guardians::join::preview(db.as_ref(), &body, now, on).await;
        respond(answer, &headers)
    }

    /// Whether the request comes from this Worker's own pages (the
    /// static page, which calls nothing), whose browser sends its own origin on a `POST`.
    fn same_origin(req: &Request) -> bool {
        let origin = req.headers().get("origin").ok().flatten();
        let own = req.url().ok().map(|u| u.origin().ascii_serialization());
        origin.is_none() || origin == own
    }

    /// Whether the `[vars]` switch `name` is `on`.
    pub(super) fn switch(env: &Env, name: &str) -> bool {
        env.var(name).is_ok_and(|v| v.to_string() == "on")
    }

    /// 32 bytes from the runtime's `crypto.getRandomValues`, or `None` if
    /// it has none (Workers always do).
    pub(super) fn random() -> Option<[u8; 32]> {
        use worker::js_sys::{Function, Reflect, Uint8Array};
        use worker::wasm_bindgen::JsCast;
        let mut out = [0u8; 32];
        let bytes = Uint8Array::new_with_length(32);
        let filled = Reflect::get(&worker::js_sys::global(), &"crypto".into())
            .ok()
            .and_then(|crypto| {
                let get = Reflect::get(&crypto, &"getRandomValues".into()).ok()?;
                let get: Function = get.dyn_into().ok()?;
                get.call1(&crypto, &bytes).ok()
            })
            .is_some();
        if !filled {
            worker::console_log!("crypto.getRandomValues is missing");
            return None;
        }
        bytes.copy_to(&mut out);
        Some(out)
    }

    fn open_db(env: &Env) -> Option<ProductDb> {
        ProductDb::open(env)
            .inspect_err(|e| worker::console_log!("product_db: {e}"))
            .ok()
    }

    fn respond(answer: api::ApiResponse, headers: &Headers) -> Result<Response> {
        headers.set("content-type", "application/json; charset=utf-8")?;
        headers.set("cache-control", "no-store")?;
        secure(headers)?;
        Ok(Response::ok(answer.body)?
            .with_status(answer.status)
            .with_headers(headers.clone()))
    }

    /// The security headers every answer carries (security rule 3).
    fn secure(headers: &Headers) -> Result<()> {
        for (name, value) in guard::SECURITY_HEADERS {
            headers.set(name, value)?;
        }
        Ok(())
    }

    /// A status path (deploy decision 0002), within its own per-IP limit.
    async fn status_call(env: &Env, ask: status::Ask, ip: Option<&str>) -> Result<Response> {
        let limiter = Binding(env.rate_limiter(guard::STATUS_LIMITER).ok());
        if let Some(refused) = guard::limit(&limiter, ip, true).await {
            return respond(refused, &Headers::new());
        }
        // `/livez` and `/infoz` look at nothing.
        let checks = if matches!(ask.probe, status::Probe::Live | status::Probe::Info) {
            Vec::new()
        } else {
            checks(env).await
        };
        // Only the log says what is wrong (standards/docs/security.md, rule 12).
        let failing = status::failing(&checks);
        if !failing.is_empty() {
            worker::console_log!("status: degraded: {}", failing.join(", "));
        }
        let deploy = status::Deploy {
            project: text_var(env, "DEPLOY_PROJECT"),
            commit: text_var(env, "DEPLOY_COMMIT"),
            time: text_var(env, "DEPLOY_TIME"),
            run: text_var(env, "DEPLOY_RUN"),
        };
        let answer = status::answer(ask, &checks, &deploy);
        let headers = Headers::new();
        headers.set("content-type", answer.content_type)?;
        headers.set("cache-control", answer.cache)?;
        secure(&headers)?;
        Ok(Response::ok(answer.body)?
            .with_status(answer.status)
            .with_headers(headers))
    }

    fn text_var(env: &Env, name: &str) -> String {
        env.var(name).map_or_default(|v| v.to_string())
    }

    /// What `/readyz` and `/healthz` look at: present, never their values.
    async fn checks(env: &Env) -> Vec<status::Check> {
        let check = |name, component, ok| status::Check {
            name,
            component,
            ok,
        };
        // Makes the first admin's row if no request has yet, so a deploy's
        // own check is enough to move the admin into the app.
        let _ = load(env).await;
        let db = d1_state(env).await;
        vec![
            check("config:auth0", "config", policy(env).is_some()),
            check(
                "binding:rate_limits",
                "system",
                [
                    guard::ADULT_LIMITER,
                    guard::STATUS_LIMITER,
                    guardians::join::JOIN_LIMITER,
                ]
                .iter()
                .all(|b| env.rate_limiter(b).is_ok()),
            ),
            check("d1:read", "datastore", db.reads),
            check("d1:admin", "datastore", db.has_admin),
        ]
    }

    thread_local! {
        /// The last D1 read's result and when, in seconds: read at most once
        /// every 30 seconds per isolate (deploy decision 0002 point 1).
        static D1_SEEN: std::cell::Cell<Option<(u64, D1State)>> = const { std::cell::Cell::new(None) };

        /// Whether this isolate has seen that Blue Eel has its first admin,
        /// so only its first request looks.
        static SEEDED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    /// What a one-row read says of Blue Eel's database.
    #[derive(Clone, Copy, Default)]
    struct D1State {
        reads: bool,
        /// Whether there is an admin; never who.
        has_admin: bool,
    }

    /// Asks Blue Eel's database for that one row.
    async fn d1_state(env: &Env) -> D1State {
        let now = worker::Date::now().as_millis() / 1000;
        if let Some((at, state)) = D1_SEEN.get()
            && now.saturating_sub(at) < 30
        {
            return state;
        }
        let row = match env.d1("DB") {
            Ok(db) => db
                .prepare(access::HAS_ADMIN)
                .first::<i64>(Some("has_admin"))
                .await
                .ok(),
            Err(_) => None,
        };
        let state = D1State {
            reads: row.is_some(),
            has_admin: row.flatten() == Some(1),
        };
        D1_SEEN.set(Some((now, state)));
        state
    }

    /// The tenant and API from `[vars]` in `wrangler.toml`. No permission:
    /// Auth0 only says who the adult is.
    fn policy(env: &Env) -> Option<Policy> {
        Some(Policy {
            issuer: env.var("AUTH0_ISSUER").ok()?.to_string(),
            audience: env.var("AUTH0_AUDIENCE").ok()?.to_string(),
            permission: None,
        })
    }

    /// Who may do what, from the `DB` binding, Blue Eel's own
    /// `jimhillr-blue-eel`. An isolate's first call makes the admin in the
    /// `AUTHZ_RELATIONSHIPS` secret the first one there, if there is none.
    pub(super) async fn load(env: &Env) -> Option<Access<NoEmails<D1Store>>> {
        let store = env
            .d1("DB")
            .ok()
            .and_then(|db| D1Store::moving(db, access::TENANT).ok())
            .map(|store| NoEmails(store.ending()));
        let Some(store) = store else {
            worker::console_log!("the DB binding is missing");
            return None;
        };
        let Some(access) = access::open(store) else {
            worker::console_log!("../authz/ doesn't load");
            return None;
        };
        if !SEEDED.get() {
            let relationships = env
                .secret("AUTHZ_RELATIONSHIPS")
                .map_or_default(|s| s.to_string());
            let now = worker::Date::now().as_millis() / 1000;
            match access::seed(&access, &relationships, now).await {
                Ok(made) => {
                    SEEDED.set(true);
                    if made {
                        worker::console_log!("the admin's row was made");
                    }
                }
                // Never the error: it can hold the secret's own words.
                Err(AccessError::BadSubject(_)) => {
                    worker::console_log!("AUTHZ_RELATIONSHIPS holds more than Blue Eel's admin");
                }
                Err(_) => worker::console_log!("the first admin couldn't be looked up"),
            }
        }
        Some(access)
    }

    async fn check(req: &Request, env: &Env) -> std::result::Result<User, Rejection> {
        let authorization = req.headers().get("authorization").ok().flatten();
        check_token(authorization.as_deref(), env).await
    }

    /// The token in the body of a `POST /api/me`, as the header it stands
    /// for. A body that doesn't say it is short is never read.
    async fn posted_token(req: &mut Request) -> Option<String> {
        let length = req.headers().get("content-length").ok().flatten()?;
        if length.parse::<usize>().ok()? > account_route::TOKEN_MAX {
            return None;
        }
        account_route::authorization(&req.text().await.ok()?)
    }

    /// [`check`], for the `Authorization` header's value.
    async fn check_token(
        authorization: Option<&str>,
        env: &Env,
    ) -> std::result::Result<User, Rejection> {
        let policy = policy(env).ok_or(Rejection::KeysUnavailable)?;
        let user = auth_sdk_token_check::check(&policy, authorization).await?;
        // A deleted account may only be kept (risk decision 0004,
        // PRIV-301), and one that can't be looked up is refused too.
        let db = open_db(env).ok_or(Rejection::AccountUnreadable)?;
        match closing::closed(&db, &user.sub).await {
            Ok(false) => Ok(user),
            Ok(true) => Err(Rejection::AccountClosed),
            Err(e) => {
                worker::console_log!("closed accounts: {e}");
                Err(Rejection::AccountUnreadable)
            }
        }
    }
}
