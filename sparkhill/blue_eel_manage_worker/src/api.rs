//! The management app's `/api/*` routes, kept free of the Workers runtime
//! so `cargo test` checks them natively on `auth_sdk_authz`'s memory store.
//! Every route but [`Route::Health`] needs a signed-in adult; the Worker
//! checks their Auth0 token, then [`crate::access`] decides what they may
//! do from `../authz/schema.zed` and the admins and experts in Blue Eel's
//! own database.
//!
//! The Experts page's two routes are `auth_sdk_access_ui`'s, shared by
//! every management app: [`wire::PATH`] for the admin's page and
//! [`wire::REQUEST_PATH`] for the "no access" page's Request access button.

use auth_sdk_access_ui::server;
use auth_sdk_access_ui::wire;
use auth_sdk_account::wire as deletion;
use auth_sdk_authz::access::{Access, AccessStore};
use auth_sdk_token_check::{Rejection, User};

use feedback_manage::wire::agent::AGENT_PATH as AGENT_ACCESS_PATH;
use feedback_worker::agent::read::READ_PATH as AGENT_READ_PATH;
use feedback_worker::agent::{ASK_PATH as AGENT_ASK_PATH, POLL_PATH as AGENT_POLL_PATH};

use crate::access::{Permissions, permissions};
use crate::feedback::{self, Author, store::FeedbackDb};
use crate::grants::wire as grants;
use crate::guardians::wire as guardian;
use crate::programs::wire as programs;
use crate::sessions::wire as session;
use crate::{asks, questions, scorecard, start, tracings, whats_new};

/// The prefix the Worker runs for (`run_worker_first` in `wrangler.toml`).
/// Every other path is a static asset that never reaches the Worker.
pub const PREFIX: &str = "/api/";

/// What the 403 says. Auth0 signs in any adult with a jimhillr account, so
/// most people who reach this are simply not appointed yet.
pub const NOT_APPOINTED: &str =
    "only Blue Eel's admin and the domain experts they appoint may use this app";

/// What a user route says when the access list can't be used at all: the
/// admin's secret didn't load or the database isn't bound.
pub const UNREADABLE: &str = "the access list could not be read";

/// An HTTP response, before it is turned into a `worker::Response`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiResponse {
    pub status: u16,
    /// A JSON body.
    pub body: String,
}

impl ApiResponse {
    pub(crate) fn json(status: u16, body: &serde_json::Value) -> Self {
        Self {
            status,
            body: body.to_string(),
        }
    }

    pub(crate) fn error(status: u16, message: &str) -> Self {
        Self::json(status, &serde_json::json!({ "error": message }))
    }

    /// The answer to a request whose token was refused.
    #[must_use]
    pub fn refused(rejection: Rejection) -> Self {
        Self::error(rejection.status(), rejection.reason())
    }
}

impl From<server::Reply> for ApiResponse {
    fn from(reply: server::Reply) -> Self {
        Self {
            status: reply.status,
            body: reply.body,
        }
    }
}

/// What a request asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// `GET /api/health`: the Worker is up. Needs no token.
    Health,
    /// `GET /api/me`: who this account is, every role it holds and what
    /// is waiting for it (sparkhill decision 0008 item 3), answered by
    /// [`crate::account::answer`].
    Me,
    /// `GET` or `POST` [`wire::PATH`]: the Experts page, admin only.
    Access,
    /// `GET` or `POST` [`wire::REQUEST_PATH`]: anyone signed in, asking
    /// to join as an expert with a note, seeing where their request
    /// stands, or accepting the expert agreement once appointed, answered
    /// by [`crate::asks::answer`] (sparkhill decision 0008 item 7).
    AccessRequest,
    /// `POST` [`wire::EMAIL_PATH`]: **Show current email** on the Experts
    /// page, admin only, answered by `server::handle_email`.
    AccessEmail,
    /// `GET` or `POST` [`feedback::wire::PATH`]: the notes on the letters,
    /// for the admin and the experts (`tune`).
    Feedback,
    /// `GET` or `POST` [`questions::wire::PATH`]: the questions Blue Eel
    /// asks its experts and their answers (expert feedback phase 1), for
    /// the admin and the experts (`tune`).
    Questions,
    /// `GET` or `POST` [`tracings::wire::PATH`]: the experts' uploaded
    /// tracings (management app phase 5), for the admin and the experts
    /// (`tune`).
    Tracings,
    /// `GET` [`scorecard::wire::PATH`]: how often each tracing check agrees
    /// with the uploaded tracings' labels, for the admin and the experts
    /// (`tune`), counts only.
    Scorecard,
    /// `GET` [`start::wire::PATH`]: how far the signed-in expert has got
    /// with what Blue Eel needs from them (expert feedback phase 3), for
    /// the admin and the experts (`tune`), each their own counts only.
    Start,
    /// `GET` or `POST` [`whats_new::wire::PATH`]: what came in on
    /// Questions and Feedback since the caller last opened them (expert
    /// feedback phase 3), for the admin and the experts (`tune`), each
    /// their own counts only.
    WhatsNew,
    /// `GET` or `POST` [`guardian::GUARDIAN_PATH`]: a signed-in adult's
    /// learners, invites and the adult question (sparkhill decision 0006),
    /// answered by [`crate::guardians::route::answer_guardian`].
    Guardian,
    /// `GET` or `POST` [`session::SESSION_PATH`]: Blue Eel, with a guardian's
    /// token, starting, checking or ending a timed learner session
    /// (sparkhill decision 0006 item 4), answered by
    /// [`crate::sessions::route::answer_session`].
    LearnerSession,
    /// `GET` or `POST` [`grants::GRANTS_PATH`]: a signed-in adult sharing
    /// a learner, or an expert or educator taking a share (sparkhill
    /// decision 0006 item 5), answered by
    /// [`crate::grants::route::answer_grants`].
    Grants,
    /// `GET` or `POST` [`programs::PROGRAMS_PATH`]: a signed-in educator or
    /// guardian making programs and setting the one a learner practices
    /// (sparkhill decision 0002 item 7), answered by
    /// [`crate::programs::handle`].
    Programs,
    /// `POST` [`guardian::JOIN_PATH`]: anyone, signed in or not, asking
    /// what kind of invitation a code opens (sparkhill decision 0008 item
    /// 8), answered by [`crate::guardians::join::preview`].
    Join,
    /// `OPTIONS` on a route Blue Eel calls (a session, guardian mode,
    /// grants, or the experts' pages, standards decision 0044):
    /// Blue Eel's browser asking first, because it calls from another
    /// origin.
    Preflight,
    /// `GET` or `POST` [`crate::flags::FLAGS_PATH`]: the admin's Flags
    /// section on the Experts page (`auth_sdk` decision 0007), answered by
    /// [`crate::flags::admin`].
    Flags,
    /// `GET` or `POST` [`crate::persona::PERSONAS_PATH`]: the Personas page and
    /// the account menu's switcher, the admin and testers about their own
    /// account (`auth_sdk` decision 0007 item 5), answered by
    /// [`crate::persona::route::answer`].
    Personas,
    /// `GET` [`auth_sdk_authz::flags::api::PATH`]: the caller's own flag
    /// choices, signed in or not, answered by [`crate::flags::for_caller`].
    CallerFlags,
    /// `GET` or `POST` [`AGENT_ACCESS_PATH`]: the admin's Agent access
    /// page (feedback decision 0001 item 4), answered by
    /// `feedback_manage::handle_agent_admin`.
    AgentAdmin,
    /// [`AGENT_ASK_PATH`] and [`AGENT_POLL_PATH`], whatever the method: an
    /// agent asking for access and hearing what the admin decided, with no
    /// sign-in, answered by `feedback_worker::handle_agent_access`.
    AgentAsk,
    /// [`AGENT_READ_PATH`], whatever the method: an agent with the admin's
    /// grant reading what [`crate::agent`] allows, answered by
    /// `feedback_worker::handle_agent_feedback`.
    AgentRead,
    /// `GET` [`crate::waiting::PATH`]: whether experts or the admin are
    /// kept waiting, two yes-or-no answers for anyone, answered by
    /// [`crate::waiting::answer`].
    ExpertSummary,
    /// `GET` [`crate::health::PATH`]: how Blue Eel is doing, for the
    /// runway bar, to anyone signed in, answered by
    /// [`crate::health::answer`].
    ProductHealth,
    /// `GET` [`crate::usage::USAGE_PATH`]: how much Blue Eel is used, as
    /// numbers, for the admin, answered by [`crate::usage::answer`].
    Usage,
    /// `GET` or `POST` [`deletion::PATH`]: **Delete my account**, **Keep my
    /// account** and where a delete stands, passed on to the account
    /// service, which checks the token itself. The one signed-in route a
    /// deleted account may still call.
    Deletion,
    /// `POST` [`deletion::CHANGED_PATH`]: the account service saying
    /// somebody's standing changed, over its service binding
    /// ([`crate::closing`]). From the internet it is a 404.
    DeletionChanged,
    /// A known path with the wrong method.
    WrongMethod,
    NotFound,
}

impl Route {
    /// Whether answering needs a signed-in user's token.
    #[must_use]
    pub fn needs_user(self) -> bool {
        matches!(
            self,
            Route::Me
                | Route::Access
                | Route::AccessRequest
                | Route::AccessEmail
                | Route::Feedback
                | Route::Questions
                | Route::Tracings
                | Route::Scorecard
                | Route::Start
                | Route::WhatsNew
                | Route::Guardian
                | Route::Grants
                | Route::Flags
                | Route::Personas
                | Route::AgentAdmin
                | Route::ProductHealth
                | Route::Usage
        )
    }

    /// Whether the route uses Blue Eel's own database.
    #[must_use]
    pub fn uses_db(self) -> bool {
        matches!(
            self,
            Route::Me
                | Route::Access
                | Route::AccessRequest
                | Route::AccessEmail
                | Route::Feedback
                | Route::Questions
                | Route::Tracings
                | Route::Scorecard
                | Route::Start
                | Route::WhatsNew
                | Route::Guardian
                | Route::Grants
                | Route::Flags
                | Route::Personas
                | Route::AgentAdmin
        )
    }

    /// Whether the route reads a request body (the Worker reads it only
    /// for these).
    #[must_use]
    pub fn takes_body(self) -> bool {
        matches!(
            self,
            Route::Access
                | Route::AccessRequest
                | Route::AccessEmail
                | Route::Feedback
                | Route::Questions
                | Route::Tracings
                | Route::WhatsNew
                | Route::Guardian
                | Route::Grants
                | Route::Flags
                | Route::Personas
                | Route::AgentAdmin
        )
    }
}

/// Whether `path` is one the Worker answers rather than the static assets.
#[must_use]
pub fn is_api(path: &str) -> bool {
    path.starts_with(PREFIX)
        || path == "/api"
        || path == auth_sdk_authz::flags::api::PATH
        || path == crate::health::PATH
}

/// Which route `method` (upper case) and `path` ask for.
#[must_use]
pub fn route(method: &str, path: &str) -> Route {
    let read = matches!(method, "GET" | "HEAD");
    let read_or_write = matches!(method, "GET" | "POST");
    match path {
        "/api/health" if read => Route::Health,
        "/api/me" if read_or_write => Route::Me,
        wire::PATH if read_or_write => Route::Access,
        wire::REQUEST_PATH if read_or_write => Route::AccessRequest,
        wire::EMAIL_PATH if method == "POST" => Route::AccessEmail,
        feedback::wire::PATH if read_or_write => Route::Feedback,
        questions::wire::PATH if read_or_write => Route::Questions,
        tracings::wire::PATH if read_or_write => Route::Tracings,
        scorecard::wire::PATH if read => Route::Scorecard,
        start::wire::PATH if read => Route::Start,
        whats_new::wire::PATH if read_or_write => Route::WhatsNew,
        crate::flags::FLAGS_PATH if read_or_write => Route::Flags,
        crate::persona::PERSONAS_PATH if read_or_write => Route::Personas,
        auth_sdk_authz::flags::api::PATH if read => Route::CallerFlags,
        AGENT_ACCESS_PATH if read_or_write => Route::AgentAdmin,
        AGENT_ASK_PATH | AGENT_POLL_PATH => Route::AgentAsk,
        AGENT_READ_PATH => Route::AgentRead,
        crate::waiting::PATH if read => Route::ExpertSummary,
        crate::health::PATH if read => Route::ProductHealth,
        crate::usage::USAGE_PATH if read => Route::Usage,
        deletion::PATH if read_or_write => Route::Deletion,
        deletion::CHANGED_PATH if method == "POST" => Route::DeletionChanged,
        "/api/me"
        | wire::PATH
        | wire::REQUEST_PATH
        | wire::EMAIL_PATH
        | deletion::PATH
        | feedback::wire::PATH
        | questions::wire::PATH
        | tracings::wire::PATH
        | scorecard::wire::PATH
        | start::wire::PATH
        | whats_new::wire::PATH
        | session::SESSION_PATH
        | guardian::GUARDIAN_PATH
        | grants::GRANTS_PATH
        | programs::PROGRAMS_PATH
        | guardian::JOIN_PATH
        | crate::flags::FLAGS_PATH
        | crate::persona::PERSONAS_PATH
        | auth_sdk_authz::flags::api::PATH
        | AGENT_ACCESS_PATH
        | crate::health::PATH
        | crate::usage::USAGE_PATH
            if method == "OPTIONS" =>
        {
            Route::Preflight
        }
        session::SESSION_PATH if read_or_write => Route::LearnerSession,
        guardian::GUARDIAN_PATH if read_or_write => Route::Guardian,
        grants::GRANTS_PATH if read_or_write => Route::Grants,
        programs::PROGRAMS_PATH if read_or_write => Route::Programs,
        guardian::JOIN_PATH if method == "POST" => Route::Join,
        "/api/health"
        | "/api/me"
        | wire::PATH
        | wire::REQUEST_PATH
        | wire::EMAIL_PATH
        | feedback::wire::PATH
        | questions::wire::PATH
        | tracings::wire::PATH
        | scorecard::wire::PATH
        | start::wire::PATH
        | whats_new::wire::PATH
        | guardian::GUARDIAN_PATH
        | grants::GRANTS_PATH
        | programs::PROGRAMS_PATH
        | guardian::JOIN_PATH
        | crate::flags::FLAGS_PATH
        | crate::persona::PERSONAS_PATH
        | auth_sdk_authz::flags::api::PATH
        | AGENT_ACCESS_PATH
        | crate::health::PATH
        | crate::usage::USAGE_PATH
        | crate::waiting::PATH
        | deletion::PATH
        | session::SESSION_PATH => Route::WrongMethod,
        _ => Route::NotFound,
    }
}

/// One request, as the Worker read it.
#[derive(Debug, Clone, Copy)]
pub struct Call<'a> {
    pub route: Route,
    /// Upper case.
    pub method: &'a str,
    /// Empty unless [`Route::takes_body`].
    pub body: &'a str,
    /// Seconds since the Unix epoch.
    pub now: u64,
}

/// Answer `call`. For a route that needs a user, `user` is the result of
/// checking the request's token and `access` Blue Eel's access, or `None`
/// when it couldn't be loaded (a 503, never a quiet "no"). `notes` is Blue
/// Eel's database for the feedback route, `None` for the others or when it
/// isn't bound.
pub async fn answer<S: AccessStore, D: FeedbackDb>(
    call: Call<'_>,
    user: Result<User, Rejection>,
    access: Option<&Access<S>>,
    notes: Option<&D>,
) -> ApiResponse {
    match call.route {
        Route::Health => return ApiResponse::json(200, &serde_json::json!({ "status": "ok" })),
        Route::WrongMethod => {
            return ApiResponse::error(405, "use GET, or POST where it changes something");
        }
        Route::NotFound
        | Route::Preflight
        | Route::LearnerSession
        | Route::Guardian
        | Route::Grants
        | Route::Programs
        | Route::Flags
        | Route::Personas
        | Route::CallerFlags
        | Route::AgentAdmin
        | Route::AgentAsk
        | Route::AgentRead
        | Route::ExpertSummary
        | Route::ProductHealth
        | Route::Usage
        | Route::Deletion
        | Route::DeletionChanged
        | Route::Join
        | Route::AccessEmail => {
            return ApiResponse::error(404, "no such API route");
        }
        Route::Me
        | Route::Access
        | Route::AccessRequest
        | Route::Feedback
        | Route::Questions
        | Route::Tracings
        | Route::Scorecard
        | Route::Start
        | Route::WhatsNew => {}
    }
    let user = match user {
        Ok(user) => user,
        Err(rejection) => return ApiResponse::refused(rejection),
    };
    let Some(access) = access else {
        return ApiResponse::error(503, UNREADABLE);
    };
    match call.route {
        Route::Me => crate::account::answer(&user, access, notes, call.now).await,
        Route::Access => {
            if call.method == "POST"
                && crate::access::permissions(access, &user.sub).await.appoint
                && let Err(refused) = asks::before_admin(notes, call.body).await
            {
                return refused;
            }
            let reply = server::handle(access, &user.sub, call.method, call.body, call.now).await;
            if call.method == "POST" && reply.status == 200 {
                asks::after_admin(notes, call.body, call.now).await;
            }
            asks::with_notes(notes, reply).await.into()
        }
        // The email comes only from the verified token (EMAIL_CLAIM), never
        // the request: the admin approves people by it. Without one nothing
        // is recorded and the page says to ask the admin directly.
        Route::AccessRequest => {
            asks::answer(&user, access, notes, call.method, call.body, call.now).await
        }
        Route::Feedback => notes_for(&user, access, notes, call).await,
        Route::Questions => questions_for(&user, access, notes, call).await,
        Route::Tracings => tracings_for(&user, access, notes, call).await,
        Route::Scorecard => scorecard_for(&user, access, notes).await,
        Route::Start => start_for(&user, access, notes).await,
        Route::WhatsNew => news_for(&user, access, notes, call).await,
        Route::Health
        | Route::WrongMethod
        | Route::NotFound
        | Route::Preflight
        | Route::LearnerSession
        | Route::Guardian
        | Route::Grants
        | Route::Programs
        | Route::Flags
        | Route::Personas
        | Route::CallerFlags
        | Route::AgentAdmin
        | Route::AgentAsk
        | Route::AgentRead
        | Route::ExpertSummary
        | Route::ProductHealth
        | Route::Usage
        | Route::Deletion
        | Route::DeletionChanged
        | Route::Join
        | Route::AccessEmail => ApiResponse::error(404, "no such API route"),
    }
}

/// The refusal for an appointed `user` who posts (`method`) without having
/// accepted the expert agreement as it is now, since it says what Blue Eel
/// does with what they write (standards decision 0057). Reading goes on.
async fn before_agreeing<S: AccessStore, D: FeedbackDb>(
    user: &User,
    access: &Access<S>,
    db: &D,
    method: &str,
) -> Option<ApiResponse> {
    if method != "POST" {
        return None;
    }
    match asks::agreed(access, db, &user.sub).await {
        Ok(true) => None,
        Ok(false) => Some(ApiResponse::error(403, asks::AGREE_FIRST)),
        Err(_) => Some(ApiResponse::error(503, UNREADABLE)),
    }
}

/// The feedback route for an appointed `user`: a 403 for anyone else.
async fn notes_for<S: AccessStore, D: FeedbackDb>(
    user: &User,
    access: &Access<S>,
    notes: Option<&D>,
    call: Call<'_>,
) -> ApiResponse {
    let Permissions { tune, appoint } = permissions(access, &user.sub).await;
    if !tune {
        return ApiResponse::error(403, NOT_APPOINTED);
    }
    let Some(notes) = notes else {
        return ApiResponse::error(503, "the notes could not be read; try again in a minute");
    };
    if let Some(refusal) = before_agreeing(user, access, notes, call.method).await {
        return refusal;
    }
    let author = Author {
        sub: &user.sub,
        admin: appoint,
    };
    feedback::handle(notes, author, call.method, call.body, call.now).await
}

/// The questions route for an appointed `user`: a 403 for anyone else.
async fn questions_for<S: AccessStore, D: FeedbackDb>(
    user: &User,
    access: &Access<S>,
    db: Option<&D>,
    call: Call<'_>,
) -> ApiResponse {
    let Permissions { tune, appoint } = permissions(access, &user.sub).await;
    if !tune {
        return ApiResponse::error(403, NOT_APPOINTED);
    }
    let Some(db) = db else {
        return ApiResponse::error(
            503,
            "the questions could not be read; try again in a minute",
        );
    };
    if let Some(refusal) = before_agreeing(user, access, db, call.method).await {
        return refusal;
    }
    let author = Author {
        sub: &user.sub,
        admin: appoint,
    };
    questions::handle(db, author, call.method, call.body, call.now).await
}

/// The tracings route for an appointed `user`: a 403 for anyone else.
async fn tracings_for<S: AccessStore, D: FeedbackDb>(
    user: &User,
    access: &Access<S>,
    db: Option<&D>,
    call: Call<'_>,
) -> ApiResponse {
    if !permissions(access, &user.sub).await.tune {
        return ApiResponse::error(403, NOT_APPOINTED);
    }
    let Some(db) = db else {
        return ApiResponse::error(503, "the tracings could not be read; try again in a minute");
    };
    if let Some(refusal) = before_agreeing(user, access, db, call.method).await {
        return refusal;
    }
    tracings::handle(db, &user.sub, call.method, call.body, call.now).await
}

/// The scorecard route for an appointed `user`: a 403 for anyone else.
async fn scorecard_for<S: AccessStore, D: FeedbackDb>(
    user: &User,
    access: &Access<S>,
    db: Option<&D>,
) -> ApiResponse {
    if !permissions(access, &user.sub).await.tune {
        return ApiResponse::error(403, NOT_APPOINTED);
    }
    let Some(db) = db else {
        return ApiResponse::error(503, scorecard::UNREADABLE);
    };
    scorecard::handle(db).await
}

/// The start route for an appointed `user`: a 403 for anyone else.
async fn start_for<S: AccessStore, D: FeedbackDb>(
    user: &User,
    access: &Access<S>,
    db: Option<&D>,
) -> ApiResponse {
    if !permissions(access, &user.sub).await.tune {
        return ApiResponse::error(403, NOT_APPOINTED);
    }
    let Some(db) = db else {
        return ApiResponse::error(503, start::UNREADABLE);
    };
    start::handle(db, &user.sub).await
}

/// The what's new route for an appointed `user`: a 403 for anyone else.
async fn news_for<S: AccessStore, D: FeedbackDb>(
    user: &User,
    access: &Access<S>,
    db: Option<&D>,
    call: Call<'_>,
) -> ApiResponse {
    if !permissions(access, &user.sub).await.tune {
        return ApiResponse::error(403, NOT_APPOINTED);
    }
    let Some(db) = db else {
        return ApiResponse::error(503, whats_new::UNREADABLE);
    };
    whats_new::handle(db, &user.sub, call.method, call.body, call.now).await
}

#[cfg(test)]
mod tests {
    use auth_sdk_authz::access::MemoryStore;

    use super::*;
    use crate::access::load;
    use crate::access::tests::{ADMIN, NOW, run, with_expert};
    use crate::feedback::tests::Sqlite;

    /// No feedback database, for the routes that don't use one.
    const NO_DB: Option<&Sqlite> = None;

    fn user(sub: &str) -> User {
        User {
            sub: sub.into(),
            email: None,
        }
    }

    fn with_email(sub: &str, email: &str) -> User {
        User {
            sub: sub.into(),
            email: Some(email.into()),
        }
    }

    fn call(route: Route, method: &'static str, body: &'static str) -> Call<'static> {
        Call {
            route,
            method,
            body,
            now: NOW,
        }
    }

    fn get(route: Route) -> Call<'static> {
        call(route, "GET", "")
    }

    fn ask(c: Call<'_>, sub: &str, access: Option<&Access<MemoryStore>>) -> ApiResponse {
        run(answer(c, Ok(user(sub)), access, NO_DB))
    }

    #[test]
    fn routes_by_method_and_path() {
        assert_eq!(route("GET", "/api/me"), Route::Me);
        assert_eq!(route("HEAD", "/api/health"), Route::Health);
        // Blue Eel's first answer, with the token in its body (PERF-304).
        assert_eq!(route("POST", "/api/me"), Route::Me);
        assert_eq!(route("DELETE", "/api/me"), Route::WrongMethod);
        assert_eq!(route("GET", "/api/access"), Route::Access);
        assert_eq!(route("POST", "/api/access"), Route::Access);
        assert_eq!(route("DELETE", "/api/access"), Route::WrongMethod);
        assert_eq!(route("GET", "/api/access/request"), Route::AccessRequest);
        assert_eq!(route("POST", "/api/access/request"), Route::AccessRequest);
        assert_eq!(route("PUT", "/api/access/request"), Route::WrongMethod);
        assert_eq!(route("POST", "/api/access/email"), Route::AccessEmail);
        assert_eq!(route("GET", "/api/access/email"), Route::WrongMethod);
        assert!(crate::guard::signed_in(Route::AccessEmail));
        assert_eq!(route("GET", "/api/letters"), Route::NotFound);
        assert_eq!(route("GET", "/api/notes"), Route::Feedback);
        assert_eq!(route("POST", "/api/notes"), Route::Feedback);
        assert_eq!(route("DELETE", "/api/notes"), Route::WrongMethod);
        assert!(Route::Feedback.takes_body());
        assert_eq!(route("GET", "/api/flags"), Route::Flags);
        assert_eq!(route("POST", "/api/flags"), Route::Flags);
        assert_eq!(route("DELETE", "/api/flags"), Route::WrongMethod);
        assert_eq!(route("GET", "/v1/flags"), Route::CallerFlags);
        assert_eq!(route("POST", "/v1/flags"), Route::WrongMethod);
        assert_eq!(route("OPTIONS", "/v1/flags"), Route::Preflight);
        assert!(Route::Flags.needs_user() && Route::Flags.takes_body());
        assert!(!Route::CallerFlags.needs_user());
        assert_eq!(route("GET", "/v1/health"), Route::ProductHealth);
        assert_eq!(route("POST", "/v1/health"), Route::WrongMethod);
        assert_eq!(route("OPTIONS", "/v1/health"), Route::Preflight);
        assert!(Route::ProductHealth.needs_user() && !Route::ProductHealth.uses_db());
        assert!(is_api("/v1/health") && is_api("/v1/flags") && !is_api("/v1/other"));
        assert_eq!(route("GET", "/api/experts/summary"), Route::ExpertSummary);
        assert_eq!(route("POST", "/api/experts/summary"), Route::WrongMethod);
        assert!(!Route::ExpertSummary.needs_user() && !Route::ExpertSummary.takes_body());
        assert_eq!(route("GET", "/api/account/deletion"), Route::Deletion);
        assert_eq!(route("POST", "/api/account/deletion"), Route::Deletion);
        assert_eq!(route("OPTIONS", "/api/account/deletion"), Route::Preflight);
        assert_eq!(route("PUT", "/api/account/deletion"), Route::WrongMethod);
        // No browser calls this one: no preflight, and nothing to a GET.
        let changed = "/api/account/deletion/changed";
        assert_eq!(route("POST", changed), Route::DeletionChanged);
        assert_eq!(route("OPTIONS", changed), Route::NotFound);
        assert_eq!(route("GET", changed), Route::NotFound);
        for r in [
            Route::Me,
            Route::Access,
            Route::AccessRequest,
            Route::Feedback,
        ] {
            assert!(r.needs_user(), "{r:?}");
        }
        assert!(!Route::Health.needs_user());
        assert!(!Route::NotFound.needs_user());
        assert!(Route::Access.takes_body() && Route::AccessRequest.takes_body());

        assert_eq!(route("GET", AGENT_ACCESS_PATH), Route::AgentAdmin);
        assert_eq!(route("POST", AGENT_ACCESS_PATH), Route::AgentAdmin);
        assert_eq!(route("DELETE", AGENT_ACCESS_PATH), Route::WrongMethod);
        assert_eq!(route("OPTIONS", AGENT_ACCESS_PATH), Route::Preflight);
        assert!(Route::AgentAdmin.needs_user());
        // The shared routes say which methods they take, and no browser
        // calls them, so there is no preflight.
        for method in ["GET", "POST", "OPTIONS"] {
            assert_eq!(route(method, AGENT_ASK_PATH), Route::AgentAsk);
            assert_eq!(route(method, AGENT_POLL_PATH), Route::AgentAsk);
            assert_eq!(route(method, AGENT_READ_PATH), Route::AgentRead);
        }
        assert!(!Route::AgentAsk.needs_user() && !Route::AgentRead.needs_user());

        assert!(is_api("/api/me") && is_api("/api") && !is_api("/apiary") && !is_api("/"));
    }

    /// `GET /api/me` for `user`, on a fresh database.
    fn me_of(user: Result<User, Rejection>, access: &Access<MemoryStore>) -> ApiResponse {
        run(answer(
            get(Route::Me),
            user,
            Some(access),
            Some(&Sqlite::new()),
        ))
    }

    #[test]
    fn the_admin_is_named_by_their_role_and_sees_who_is_waiting() {
        let access = load(ADMIN, MemoryStore::moving()).unwrap();
        run(access.ask("auth0|parent", "", "pat@example.com", NOW)).unwrap();
        let response = me_of(Ok(user("auth0|owner")), &access);
        assert_eq!(response.status, 200);
        assert_eq!(
            response.body,
            r#"{"roles":["admin"],"sub":"auth0|owner","waiting":{"admin_changes":[{"at":1797033600,"id":1,"text":"Admin (access since Dec 12, 2026) became the first admin."}],"attention":{"access":{"open":1},"answers":{"open":0},"feedback":{"new":0},"notes":{"open":0},"support":{"open":0}},"expert_requests":1}}"#
        );
    }

    #[test]
    fn an_appointed_expert_is_an_expert_and_sees_no_waiting_count() {
        let access = with_expert();
        let response = me_of(Ok(user("auth0|expert")), &access);
        assert_eq!(response.status, 200);
        assert_eq!(
            response.body,
            r#"{"roles":["expert"],"sub":"auth0|expert","waiting":{"expert_agreement":true}}"#
        );
    }

    #[test]
    fn a_signed_in_adult_nobody_appointed_holds_no_role() {
        let access = load(ADMIN, MemoryStore::moving()).unwrap();
        let response = me_of(Ok(user("auth0|parent")), &access);
        assert_eq!(response.status, 200);
        assert!(response.body.contains(r#""roles":[]"#), "{}", response.body);
    }

    #[test]
    fn with_no_admin_nobody_is_the_admin() {
        let access = load("", MemoryStore::moving()).unwrap();
        let response = me_of(Ok(user("auth0|owner")), &access);
        assert!(response.body.contains(r#""roles":[]"#), "{}", response.body);
    }

    #[test]
    fn an_unreadable_access_list_is_a_503_not_a_quiet_no() {
        for route in [Route::Me, Route::Access, Route::AccessRequest] {
            let response = ask(get(route), "auth0|owner", None);
            assert_eq!(response.status, 503, "{route:?}");
            assert!(response.body.contains(UNREADABLE));
        }
    }

    #[test]
    fn only_the_admin_opens_the_experts_page() {
        let access = with_expert();
        let page = ask(get(Route::Access), "auth0|owner", Some(&access));
        assert_eq!(page.status, 200);
        let page: wire::AccessPage = serde_json::from_str(&page.body).unwrap();
        // The admin is on the list too, by no email: nobody typed theirs in.
        let emails: Vec<_> = page.people.iter().map(|p| p.email.as_deref()).collect();
        assert_eq!(emails.len(), 2);
        assert!(emails.contains(&Some("ana@example.com")));
        let levels: Vec<_> = page.levels.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(levels, ["Admin", "Domain expert", "Tester"]);
        for sub in ["auth0|expert", "auth0|parent"] {
            let refused = ask(get(Route::Access), sub, Some(&access));
            assert_eq!(refused.status, 403, "{sub}");
            assert!(!refused.body.contains("ana@"), "{sub}");
        }
    }

    #[test]
    fn the_admin_removes_an_expert_and_they_lose_the_app() {
        let access = with_expert();
        let body = r#"{"action":"remove","sub":"auth0|expert"}"#;
        let removed = ask(
            call(Route::Access, "POST", body),
            "auth0|owner",
            Some(&access),
        );
        assert_eq!(removed.status, 200, "{}", removed.body);
        let me = me_of(Ok(user("auth0|expert")), &access);
        assert!(me.body.contains(r#""roles":[]"#), "{}", me.body);
    }

    #[test]
    fn only_an_adult_who_accepted_the_agreement_is_made_an_admin() {
        let access = with_expert();
        let db = Sqlite::new();
        let promote = |who: &str| {
            let body = r#"{"action":"make_admin","sub":"auth0|expert"}"#;
            let post = call(Route::Access, "POST", body);
            run(answer(post, Ok(user(who)), Some(&access), Some(&db)))
        };
        let early = promote("auth0|owner");
        assert_eq!(early.status, 409, "{}", early.body);
        assert!(early.body.contains(asks::NOT_YET_ADMIN));
        crate::agreements::tests::accepted(&db, "auth0|expert");
        // Someone who can't appoint is told no more than before.
        assert_eq!(promote("auth0|expert").status, 403);
        // A child's birth year outweighs the agreement.
        let blocked = |yes: u8| {
            db.batch(&format!(
                "INSERT OR REPLACE INTO blue_eel_adults (sub, guardian, educator, blocked, notice, confirmed_at, consent_method, consent_at)
                 VALUES ('auth0|expert', 0, 0, {yes}, 1, 5, '', 0)"
            ));
        };
        blocked(1);
        assert_eq!(promote("auth0|owner").status, 409);
        blocked(0);
        db.batch(&format!(
            "INSERT INTO blue_eel_access_grants (grant_id, learner_id, grantee_sub, email, kind, scopes, approved_by, approved_at, expires_at, notice)
             VALUES ('g', 'robin', 'auth0|expert', 'ana@example.com', 'expert', 'progress', 'auth0|sam', 5, {}, 1)",
            NOW + 1_000_000
        ));
        let made = promote("auth0|owner");
        assert_eq!(made.status, 200, "{}", made.body);
        // An admin holds no grant.
        assert_eq!(db.count("blue_eel_access_grants"), 0);
        // Both see it on their next page.
        for who in ["auth0|owner", "auth0|expert"] {
            let me = run(answer(
                get(Route::Me),
                Ok(user(who)),
                Some(&access),
                Some(&db),
            ));
            assert!(me.body.contains(r#""roles":["admin"]"#), "{}", me.body);
            assert!(me.body.contains(r#""admin_changes":["#), "{}", me.body);
        }
    }

    #[test]
    fn asking_without_a_verified_email_records_nothing() {
        let access = load(ADMIN, MemoryStore::moving()).unwrap();
        let db = Sqlite::new();
        let asked = run(answer(
            call(
                Route::AccessRequest,
                "POST",
                r#"{"action":"ask","note":"Hi"}"#,
            ),
            Ok(user("auth0|parent")),
            Some(&access),
            Some(&db),
        ));
        assert_eq!(asked.status, 400);
        assert!(asked.body.contains("ask the admin directly"));
        assert_eq!(run(access.waiting("auth0|owner", NOW)).unwrap(), 0);
    }

    #[test]
    fn someone_asks_with_their_verified_email_and_the_admin_approves() {
        let access = load(ADMIN, MemoryStore::moving()).unwrap();
        let db = Sqlite::new();
        let pat = || Ok(with_email("auth0|parent", "pat@example.com"));
        let on_db = |c: Call<'_>, who: Result<User, Rejection>| {
            run(answer(c, who, Some(&access), Some(&db)))
        };
        let asked = on_db(
            call(
                Route::AccessRequest,
                "POST",
                r#"{"action":"ask","note":"I teach reading."}"#,
            ),
            pat(),
        );
        assert_eq!(asked.status, 200, "{}", asked.body);
        assert!(
            asked.body.contains(r#""state":"waiting""#),
            "{}",
            asked.body
        );
        let me = |who| run(answer(get(Route::Me), who, Some(&access), Some(&db)));
        let waiting = me(pat());
        assert!(
            waiting.body.contains(r#""my_expert_request":"#),
            "{}",
            waiting.body
        );

        let owner = me(Ok(user("auth0|owner")));
        assert!(
            owner.body.contains(r#""expert_requests":1"#),
            "{}",
            owner.body
        );
        // The admin reads the note beside the request.
        let page = on_db(get(Route::Access), Ok(user("auth0|owner")));
        assert!(
            page.body.contains(r#""note":"I teach reading.""#),
            "{}",
            page.body
        );

        let approve = r#"{"action":"approve","sub":"auth0|parent","relation":"domain_expert"}"#;
        let approved = on_db(
            call(Route::Access, "POST", approve),
            Ok(user("auth0|owner")),
        );
        assert_eq!(approved.status, 200, "{}", approved.body);
        let now_in = me(pat());
        assert_eq!(now_in.status, 200, "{}", now_in.body);
        assert!(now_in.body.contains(r#""roles":["expert"]"#));
        assert!(now_in.body.contains(r#""expert_agreement":true"#));
        // The agreement, which every grant waits for (`grants::may_receive`).
        let agreed = on_db(
            call(
                Route::AccessRequest,
                "POST",
                crate::agreements::tests::agree(),
            ),
            pat(),
        );
        assert_eq!(agreed.status, 200, "{}", agreed.body);
        assert!(!me(pat()).body.contains("expert_agreement"));
    }

    #[test]
    fn user_routes_refuse_with_the_rejections_status_and_never_name_anyone() {
        let access = with_expert();
        for route in [Route::Me, Route::Access, Route::AccessRequest] {
            for (rejection, status) in [
                (Rejection::NoToken, 401),
                (Rejection::BadSignature, 401),
                (Rejection::Expired, 401),
                (Rejection::KeysUnavailable, 503),
            ] {
                let response = run(answer(get(route), Err(rejection), Some(&access), NO_DB));
                assert_eq!(response.status, status, "{route:?} {rejection:?}");
                assert!(response.body.contains("\"error\""));
                assert!(!response.body.contains("sub"));
                assert!(!response.body.contains("ana@"));
            }
        }
    }

    #[test]
    fn health_and_errors_need_no_token() {
        let none: Option<&Access<MemoryStore>> = None;
        let answer_of =
            |route| run(answer(get(route), Err(Rejection::NoToken), none, NO_DB)).status;
        assert_eq!(answer_of(Route::Health), 200);
        assert_eq!(answer_of(Route::WrongMethod), 405);
        assert_eq!(answer_of(Route::NotFound), 404);
    }

    #[test]
    fn experts_and_the_admin_use_the_feedback_and_nobody_else_does() {
        let access = with_expert();
        let notes = Sqlite::new();
        crate::agreements::tests::accepted(&notes, "auth0|expert");
        let note = r#"{"action":"add","version":"v2","letter":"a","text":"Too wide","name":"Ana"}"#;
        let post = call(Route::Feedback, "POST", note);
        let added = run(answer(
            post,
            Ok(user("auth0|expert")),
            Some(&access),
            Some(&notes),
        ));
        assert_eq!(added.status, 200, "{}", added.body);
        assert!(added.body.contains(r#""may_set_state":false"#));
        let admin = run(answer(
            get(Route::Feedback),
            Ok(user("auth0|owner")),
            Some(&access),
            Some(&notes),
        ));
        assert!(admin.body.contains("Too wide") && admin.body.contains(r#""may_set_state":true"#));

        for refused in [post, get(Route::Feedback)] {
            let stranger = run(answer(
                refused,
                Ok(user("auth0|parent")),
                Some(&access),
                Some(&notes),
            ));
            assert_eq!(stranger.status, 403);
            assert!(!stranger.body.contains("Too wide"));
        }
        let expired = run(answer(
            get(Route::Feedback),
            Err(Rejection::Expired),
            Some(&access),
            Some(&notes),
        ));
        assert_eq!(expired.status, 401);
        assert!(!expired.body.contains("Too wide"));
    }

    #[test]
    fn experts_and_the_admin_answer_questions_and_nobody_else_does() {
        assert_eq!(route("GET", "/api/questions"), Route::Questions);
        assert_eq!(route("POST", "/api/questions"), Route::Questions);
        assert_eq!(route("DELETE", "/api/questions"), Route::WrongMethod);
        assert_eq!(route("OPTIONS", "/api/questions"), Route::Preflight);
        let questions = Route::Questions;
        assert!(questions.needs_user() && questions.uses_db() && questions.takes_body());
        let access = with_expert();
        let db = Sqlite::new();
        crate::agreements::tests::accepted(&db, "auth0|expert");
        let answer_ = r#"{"action":"answer","question":"default-look","choice":"Not sure","text":"Teal is calm","name":"Ana"}"#;
        let post = call(Route::Questions, "POST", answer_);
        let sent = run(answer(
            post,
            Ok(user("auth0|expert")),
            Some(&access),
            Some(&db),
        ));
        assert_eq!(sent.status, 200, "{}", sent.body);
        assert!(sent.body.contains(r#""may_close":false"#));
        let admin = run(answer(
            get(Route::Questions),
            Ok(user("auth0|owner")),
            Some(&access),
            Some(&db),
        ));
        assert!(admin.body.contains("Teal is calm") && admin.body.contains(r#""may_close":true"#));
        for refused in [post, get(Route::Questions)] {
            let stranger = run(answer(
                refused,
                Ok(user("auth0|parent")),
                Some(&access),
                Some(&db),
            ));
            assert_eq!(stranger.status, 403);
            assert!(!stranger.body.contains("Teal is calm"));
        }
        let expired = run(answer(
            get(Route::Questions),
            Err(Rejection::Expired),
            Some(&access),
            Some(&db),
        ));
        assert_eq!(expired.status, 401);
        let no_db = ask(get(Route::Questions), "auth0|expert", Some(&access));
        assert_eq!(no_db.status, 503);
    }

    #[test]
    fn experts_and_the_admin_upload_tracings_and_nobody_else_does() {
        assert_eq!(route("GET", "/api/tracings"), Route::Tracings);
        assert_eq!(route("POST", "/api/tracings"), Route::Tracings);
        assert_eq!(route("DELETE", "/api/tracings"), Route::WrongMethod);
        let tracings = Route::Tracings;
        assert!(tracings.needs_user() && tracings.uses_db() && tracings.takes_body());
        let access = with_expert();
        let db = Sqlite::new();
        let for_ = |sub: &str| {
            run(answer(
                get(Route::Tracings),
                Ok(user(sub)),
                Some(&access),
                Some(&db),
            ))
            .status
        };
        assert_eq!(for_("auth0|expert"), 200);
        assert_eq!(for_("auth0|owner"), 200);
        assert_eq!(for_("auth0|parent"), 403);
        let expired = run(answer(
            get(Route::Tracings),
            Err(Rejection::Expired),
            Some(&access),
            Some(&db),
        ));
        assert_eq!(expired.status, 401);
        let no_db = ask(get(Route::Tracings), "auth0|expert", Some(&access));
        assert_eq!(no_db.status, 503);
    }

    #[test]
    fn experts_and_the_admin_see_what_is_new_and_nobody_else_does() {
        assert_eq!(route("GET", "/api/whats-new"), Route::WhatsNew);
        assert_eq!(route("POST", "/api/whats-new"), Route::WhatsNew);
        assert_eq!(route("DELETE", "/api/whats-new"), Route::WrongMethod);
        assert_eq!(route("OPTIONS", "/api/whats-new"), Route::Preflight);
        let new = Route::WhatsNew;
        assert!(new.needs_user() && new.uses_db() && new.takes_body());
        let access = with_expert();
        let db = Sqlite::new();
        let opened = r#"{"opened":"questions"}"#;
        let send = |user| {
            run(answer(
                call(Route::WhatsNew, "POST", opened),
                user,
                Some(&access),
                Some(&db),
            ))
            .status
        };
        assert_eq!(send(Ok(user("auth0|parent"))), 403);
        assert_eq!(send(Err(Rejection::Expired)), 401);
        assert_eq!(db.count("blue_eel_expert_opened"), 0);
        assert_eq!(send(Ok(user("auth0|expert"))), 200);
        assert_eq!(send(Ok(user("auth0|owner"))), 200);
        let unbound = ask(get(Route::WhatsNew), "auth0|expert", Some(&access));
        assert_eq!(unbound.status, 503);
    }

    #[test]
    fn experts_and_the_admin_see_how_far_they_got_and_nobody_else_does() {
        assert_eq!(route("GET", "/api/start"), Route::Start);
        assert_eq!(route("POST", "/api/start"), Route::WrongMethod);
        assert_eq!(route("OPTIONS", "/api/start"), Route::Preflight);
        let start = Route::Start;
        assert!(start.needs_user() && start.uses_db() && !start.takes_body());
        let access = with_expert();
        let db = Sqlite::new();
        let for_ = |sub: &str| {
            run(answer(
                get(Route::Start),
                Ok(user(sub)),
                Some(&access),
                Some(&db),
            ))
            .status
        };
        assert_eq!(for_("auth0|expert"), 200);
        assert_eq!(for_("auth0|owner"), 200);
        assert_eq!(for_("auth0|parent"), 403);
        let expired = run(answer(
            get(Route::Start),
            Err(Rejection::Expired),
            Some(&access),
            Some(&db),
        ));
        assert_eq!(expired.status, 401);
        let no_db = ask(get(Route::Start), "auth0|expert", Some(&access));
        assert_eq!(no_db.status, 503);
    }

    #[test]
    fn experts_and_the_admin_see_the_scorecard_and_nobody_else_does() {
        let path = "/api/tracings/scorecard";
        assert_eq!(route("GET", path), Route::Scorecard);
        assert_eq!(route("POST", path), Route::WrongMethod);
        assert_eq!(route("OPTIONS", path), Route::Preflight);
        let scorecard = Route::Scorecard;
        assert!(scorecard.needs_user() && scorecard.uses_db() && !scorecard.takes_body());
        let access = with_expert();
        let db = Sqlite::new();
        let send = |user| {
            let call = get(Route::Scorecard);
            run(answer(call, user, Some(&access), Some(&db))).status
        };
        assert_eq!(send(Ok(user("auth0|expert"))), 200);
        assert_eq!(send(Ok(user("auth0|owner"))), 200);
        assert_eq!(send(Ok(user("auth0|parent"))), 403);
        assert_eq!(send(Err(Rejection::Expired)), 401);
        let unbound = ask(get(Route::Scorecard), "auth0|expert", Some(&access));
        assert_eq!(unbound.status, 503);
    }

    #[test]
    fn feedback_without_its_database_is_a_503() {
        let access = with_expert();
        let response = ask(get(Route::Feedback), "auth0|expert", Some(&access));
        assert_eq!(response.status, 503);
        assert!(response.body.contains("could not be read"));
    }

    #[test]
    fn blue_eels_routes_ask_first_from_its_origin() {
        assert_eq!(route("GET", "/api/guardian"), Route::Guardian);
        assert_eq!(route("POST", "/api/guardian"), Route::Guardian);
        assert_eq!(route("PUT", "/api/guardian"), Route::WrongMethod);
        // Blue Eel's guardian mode calls it from its own origin (decision 0006
        // item 13), so its browser asks first.
        assert_eq!(route("OPTIONS", "/api/guardian"), Route::Preflight);
        // `/join` asks with no token (decision 0008 item 8), and only POSTs,
        // so a code never sits in an address or a log line.
        assert_eq!(route("POST", "/api/join"), Route::Join);
        assert_eq!(route("GET", "/api/join"), Route::WrongMethod);
        assert_eq!(route("OPTIONS", "/api/join"), Route::Preflight);
        assert!(!Route::Join.needs_user() && !crate::guard::signed_in(Route::Join));
        assert!(!Route::Join.uses_db());
        // So are the experts' pages (standards decision 0044) and grants.
        for path in [
            "/api/me",
            "/api/access",
            "/api/access/request",
            "/api/access/email",
            "/api/questions",
            "/api/notes",
            "/api/tracings",
            "/api/grants",
            "/api/learner/session",
        ] {
            assert_eq!(route("OPTIONS", path), Route::Preflight, "{path}");
        }
        assert!(!Route::Preflight.needs_user() && !Route::Preflight.uses_db());
        // No device pairing (sparkhill decision 0006 item 4, 2026-12-13),
        // and no device-keyed sharing (decision 0005, retired 2026-12-22).
        for path in [
            "/api/learner/pair",
            "/api/learner/grants",
            "/api/learner/tracings",
            "/api/learners",
        ] {
            for method in ["GET", "POST", "OPTIONS"] {
                assert_eq!(route(method, path), Route::NotFound, "{method} {path}");
            }
        }
        assert!(Route::Guardian.needs_user());
        assert!(Route::Guardian.uses_db() && Route::Guardian.takes_body());
    }
}
