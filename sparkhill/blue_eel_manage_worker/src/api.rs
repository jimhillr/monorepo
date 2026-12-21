//! The management app's `/api/*` routes, kept free of the Workers runtime
//! so `cargo test` checks them natively on `auth_sdk_authz`'s memory store.
//! Every route but [`Route::Health`] needs a signed-in adult; the Worker
//! checks their Auth0 token, then [`crate::access`] decides what they may
//! do from `../authz/schema.zed`, the admin's sealed grant and the experts
//! the admin appointed.
//!
//! The Experts page's two routes are `auth_sdk_access_ui`'s, shared by
//! every management app: [`wire::PATH`] for the admin's page and
//! [`wire::REQUEST_PATH`] for the "no access" page's Request access button.

use auth_sdk_access_ui::server;
use auth_sdk_access_ui::wire;
use auth_sdk_authz::access::{Access, AccessStore};
use auth_sdk_token_check::{Rejection, User};

use crate::access::{Permissions, permissions};
use crate::feedback::{self, Author, store::FeedbackDb};
use crate::grants::wire as grants;
use crate::guardians::wire as guardian;
use crate::learners::{self, wire as sharing};
use crate::sessions::wire as session;
use crate::{asks, tracings};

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
    /// `GET` or `POST` [`feedback::wire::PATH`]: the notes on the letters,
    /// for the admin and the experts (`tune`).
    Feedback,
    /// `GET` or `POST` [`tracings::wire::PATH`]: the experts' uploaded
    /// tracings (management app phase 5), for the admin and the experts
    /// (`tune`).
    Tracings,
    /// `GET` or `POST` [`sharing::LEARNERS_PATH`]: the learners who share
    /// with this expert (`tune`), and one learner's drawings.
    Learners,
    /// `GET` or `POST` [`sharing::GRANTS_PATH`]: Blue Eel, with a learner's
    /// key, sharing with an expert or stopping.
    LearnerGrants,
    /// `POST` [`sharing::TRACINGS_PATH`]: Blue Eel, with a learner's key,
    /// sending one finished tracing.
    LearnerTracings,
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
    /// `POST` [`guardian::JOIN_PATH`]: anyone, signed in or not, asking
    /// what kind of invitation a code opens (sparkhill decision 0008 item
    /// 8), answered by [`crate::guardians::join::preview`].
    Join,
    /// `OPTIONS` on a route Blue Eel calls (a learner route, a session,
    /// guardian mode, or the experts' pages, standards decision 0044):
    /// Blue Eel's browser asking first, because it calls from another
    /// origin.
    LearnerPreflight,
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
                | Route::Feedback
                | Route::Tracings
                | Route::Learners
                | Route::Guardian
                | Route::Grants
        )
    }

    /// Whether the route is Blue Eel's, called with a learner's key from
    /// Blue Eel's origin rather than an Auth0 token.
    #[must_use]
    pub fn is_learners(self) -> bool {
        matches!(
            self,
            Route::LearnerGrants | Route::LearnerTracings | Route::LearnerPreflight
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
                | Route::Feedback
                | Route::Tracings
                | Route::Learners
                | Route::LearnerGrants
                | Route::LearnerTracings
                | Route::Guardian
                | Route::Grants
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
                | Route::Feedback
                | Route::Tracings
                | Route::Learners
                | Route::LearnerGrants
                | Route::LearnerTracings
                | Route::Guardian
                | Route::Grants
        )
    }
}

/// Whether `path` is one the Worker answers rather than the static assets.
#[must_use]
pub fn is_api(path: &str) -> bool {
    path.starts_with(PREFIX) || path == "/api"
}

/// Which route `method` (upper case) and `path` ask for.
#[must_use]
pub fn route(method: &str, path: &str) -> Route {
    let read = matches!(method, "GET" | "HEAD");
    let read_or_write = matches!(method, "GET" | "POST");
    match path {
        "/api/health" if read => Route::Health,
        "/api/me" if read => Route::Me,
        wire::PATH if read_or_write => Route::Access,
        wire::REQUEST_PATH if read_or_write => Route::AccessRequest,
        feedback::wire::PATH if read_or_write => Route::Feedback,
        tracings::wire::PATH if read_or_write => Route::Tracings,
        sharing::LEARNERS_PATH if read_or_write => Route::Learners,
        "/api/me"
        | wire::PATH
        | wire::REQUEST_PATH
        | feedback::wire::PATH
        | tracings::wire::PATH
        | sharing::LEARNERS_PATH
        | sharing::GRANTS_PATH
        | sharing::TRACINGS_PATH
        | session::SESSION_PATH
        | guardian::GUARDIAN_PATH
        | grants::GRANTS_PATH
        | guardian::JOIN_PATH
            if method == "OPTIONS" =>
        {
            Route::LearnerPreflight
        }
        session::SESSION_PATH if read_or_write => Route::LearnerSession,
        sharing::GRANTS_PATH if read_or_write => Route::LearnerGrants,
        sharing::TRACINGS_PATH if method == "POST" => Route::LearnerTracings,
        guardian::GUARDIAN_PATH if read_or_write => Route::Guardian,
        grants::GRANTS_PATH if read_or_write => Route::Grants,
        guardian::JOIN_PATH if method == "POST" => Route::Join,
        "/api/health"
        | "/api/me"
        | wire::PATH
        | wire::REQUEST_PATH
        | feedback::wire::PATH
        | tracings::wire::PATH
        | sharing::LEARNERS_PATH
        | sharing::GRANTS_PATH
        | sharing::TRACINGS_PATH
        | guardian::GUARDIAN_PATH
        | grants::GRANTS_PATH
        | guardian::JOIN_PATH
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
        | Route::LearnerGrants
        | Route::LearnerTracings
        | Route::LearnerPreflight
        | Route::LearnerSession
        | Route::Guardian
        | Route::Grants
        | Route::Join => {
            return ApiResponse::error(404, "no such API route");
        }
        Route::Me
        | Route::Access
        | Route::AccessRequest
        | Route::Feedback
        | Route::Tracings
        | Route::Learners => {}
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
        Route::Tracings => tracings_for(&user, access, notes, call).await,
        Route::Learners => learners_for(&user, access, notes, call).await,
        Route::Health
        | Route::WrongMethod
        | Route::NotFound
        | Route::LearnerGrants
        | Route::LearnerTracings
        | Route::LearnerPreflight
        | Route::LearnerSession
        | Route::Guardian
        | Route::Grants
        | Route::Join => ApiResponse::error(404, "no such API route"),
    }
}

/// What Blue Eel is told while sharing with experts is switched off
/// (`LEARNER_SHARING` in `wrangler.toml`).
pub const SHARING_OFF: &str = "sharing with experts isn't open yet";

/// Answer one of Blue Eel's calls ([`Route::is_learners`]). `learner` is
/// the hash of the key in its `Authorization` header, `None` when there
/// was none or it was malformed; `sharing_on` is the `LEARNER_SHARING`
/// switch. The Worker adds the CORS headers.
pub async fn answer_learner<S: AccessStore, D: FeedbackDb>(
    call: Call<'_>,
    learner: Option<&str>,
    sharing_on: bool,
    access: Option<&Access<S>>,
    db: Option<&D>,
) -> ApiResponse {
    if call.route == Route::LearnerPreflight {
        return ApiResponse {
            status: 204,
            body: String::new(),
        };
    }
    if !sharing_on {
        return ApiResponse::error(503, SHARING_OFF);
    }
    let Some(learner) = learner else {
        return ApiResponse::error(401, "this device's learner key is missing or malformed");
    };
    let Some(db) = db else {
        return ApiResponse::error(503, "sharing could not be read; try again in a minute");
    };
    match call.route {
        Route::LearnerGrants => {
            let Some(access) = access else {
                return ApiResponse::error(503, UNREADABLE);
            };
            learners::grants(db, access, learner, call.method, call.body, call.now).await
        }
        Route::LearnerTracings => learners::tracing(db, learner, call.body, call.now).await,
        _ => ApiResponse::error(404, "no such API route"),
    }
}

/// The Learners page for a signed-in expert: a 403 for anyone who may not
/// `tune`. Being the admin isn't enough: a learner shares with one expert
/// by name, and nobody else sees them.
async fn learners_for<S: AccessStore, D: FeedbackDb>(
    user: &User,
    access: &Access<S>,
    db: Option<&D>,
    call: Call<'_>,
) -> ApiResponse {
    if !permissions(access, &user.sub).await.tune {
        return ApiResponse::error(403, NOT_APPOINTED);
    }
    let Some(db) = db else {
        return ApiResponse::error(503, "sharing could not be read; try again in a minute");
    };
    // No learner's practice reaches an expert before they accept the
    // expert agreement (sparkhill decision 0008 item 7).
    match asks::agreed(access, db, &user.sub).await {
        Ok(true) => {}
        Ok(false) => return ApiResponse::error(403, asks::AGREE_FIRST),
        Err(_) => {
            return ApiResponse::error(503, "sharing could not be read; try again in a minute");
        }
    }
    learners::for_expert(db, &user.sub, call.method, call.body, call.now).await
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
    let author = Author {
        sub: &user.sub,
        admin: appoint,
    };
    feedback::handle(notes, author, call.method, call.body, call.now).await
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
    tracings::handle(db, &user.sub, call.method, call.body, call.now).await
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
        assert_eq!(route("POST", "/api/me"), Route::WrongMethod);
        assert_eq!(route("GET", "/api/access"), Route::Access);
        assert_eq!(route("POST", "/api/access"), Route::Access);
        assert_eq!(route("DELETE", "/api/access"), Route::WrongMethod);
        assert_eq!(route("GET", "/api/access/request"), Route::AccessRequest);
        assert_eq!(route("POST", "/api/access/request"), Route::AccessRequest);
        assert_eq!(route("PUT", "/api/access/request"), Route::WrongMethod);
        assert_eq!(route("GET", "/api/letters"), Route::NotFound);
        assert_eq!(route("GET", "/api/feedback"), Route::Feedback);
        assert_eq!(route("POST", "/api/feedback"), Route::Feedback);
        assert_eq!(route("DELETE", "/api/feedback"), Route::WrongMethod);
        assert!(Route::Feedback.takes_body());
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
        let access = load(ADMIN, MemoryStore::new()).unwrap();
        run(access.ask("auth0|parent", "pat@example.com", NOW)).unwrap();
        let response = me_of(Ok(user("auth0|owner")), &access);
        assert_eq!(response.status, 200);
        assert_eq!(
            response.body,
            r#"{"roles":["admin"],"sub":"auth0|owner","waiting":{"expert_requests":1}}"#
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
        let access = load(ADMIN, MemoryStore::new()).unwrap();
        let response = me_of(Ok(user("auth0|parent")), &access);
        assert_eq!(response.status, 200);
        assert!(response.body.contains(r#""roles":[]"#), "{}", response.body);
    }

    #[test]
    fn with_no_admin_nobody_is_the_admin() {
        let access = load("", MemoryStore::new()).unwrap();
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
        assert_eq!(page.people.len(), 1);
        assert_eq!(page.people[0].email, "ana@example.com");
        assert_eq!(page.levels[0].name, "Domain expert");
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
    fn asking_without_a_verified_email_records_nothing() {
        let access = load(ADMIN, MemoryStore::new()).unwrap();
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
        let access = load(ADMIN, MemoryStore::new()).unwrap();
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
        // No learner's practice before the agreement, then the page opens.
        assert_eq!(on_db(get(Route::Learners), pat()).status, 403);
        let agreed = on_db(
            call(Route::AccessRequest, "POST", r#"{"action":"agree"}"#),
            pat(),
        );
        assert_eq!(agreed.status, 200, "{}", agreed.body);
        assert_eq!(on_db(get(Route::Learners), pat()).status, 200);
        assert!(!me(pat()).body.contains("expert_agreement"));
    }

    #[test]
    fn an_expert_who_changed_their_email_shows_the_new_one() {
        let access = with_expert();
        let me = me_of(Ok(with_email("auth0|expert", "ana@new.example")), &access);
        assert_eq!(me.status, 200);
        let page = ask(get(Route::Access), "auth0|owner", Some(&access));
        assert!(page.body.contains("ana@new.example"), "{}", page.body);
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
    fn feedback_without_its_database_is_a_503() {
        let access = with_expert();
        let response = ask(get(Route::Feedback), "auth0|expert", Some(&access));
        assert_eq!(response.status, 503);
        assert!(response.body.contains("could not be read"));
    }

    #[test]
    fn learner_routes_are_blue_eels_and_need_no_token() {
        assert_eq!(route("GET", "/api/learner/grants"), Route::LearnerGrants);
        assert_eq!(route("POST", "/api/learner/grants"), Route::LearnerGrants);
        assert_eq!(
            route("OPTIONS", "/api/learner/grants"),
            Route::LearnerPreflight
        );
        assert_eq!(
            route("POST", "/api/learner/tracings"),
            Route::LearnerTracings
        );
        assert_eq!(route("GET", "/api/learner/tracings"), Route::WrongMethod);
        assert_eq!(route("GET", "/api/learners"), Route::Learners);
        assert_eq!(route("DELETE", "/api/learners"), Route::WrongMethod);
        for r in [
            Route::LearnerGrants,
            Route::LearnerTracings,
            Route::LearnerPreflight,
        ] {
            assert!(r.is_learners() && !r.needs_user(), "{r:?}");
        }
        assert!(Route::Learners.needs_user() && !Route::Learners.is_learners());
        assert_eq!(route("GET", "/api/guardian"), Route::Guardian);
        assert_eq!(route("POST", "/api/guardian"), Route::Guardian);
        assert_eq!(route("PUT", "/api/guardian"), Route::WrongMethod);
        // Blue Eel's guardian mode calls it from its own origin (decision 0006
        // item 13), so its browser asks first.
        assert_eq!(route("OPTIONS", "/api/guardian"), Route::LearnerPreflight);
        // `/join` asks with no token (decision 0008 item 8), and only POSTs,
        // so a code never sits in an address or a log line.
        assert_eq!(route("POST", "/api/join"), Route::Join);
        assert_eq!(route("GET", "/api/join"), Route::WrongMethod);
        assert_eq!(route("OPTIONS", "/api/join"), Route::LearnerPreflight);
        assert!(!Route::Join.needs_user() && !crate::guard::signed_in(Route::Join));
        assert!(!Route::Join.is_learners() && !Route::Join.uses_db());
        // So are the experts' pages (standards decision 0044).
        for path in [
            "/api/me",
            "/api/access",
            "/api/access/request",
            "/api/feedback",
            "/api/tracings",
            "/api/learners",
        ] {
            assert_eq!(route("OPTIONS", path), Route::LearnerPreflight, "{path}");
        }
        // No device pairing (sparkhill decision 0006 item 4, 2026-12-13).
        assert_eq!(route("POST", "/api/learner/pair"), Route::NotFound);
        assert!(Route::Guardian.needs_user() && !Route::Guardian.is_learners());
        assert!(Route::Guardian.uses_db() && Route::Guardian.takes_body());
        // Through the experts' door, a learner route is not found.
        let none: Option<&Access<MemoryStore>> = None;
        let through_answer = run(answer(
            get(Route::LearnerGrants),
            Ok(user("auth0|owner")),
            none,
            NO_DB,
        ));
        assert_eq!(through_answer.status, 404);
    }

    #[test]
    fn learner_calls_wait_for_the_switch_and_a_key() {
        let access = with_expert();
        let db = Sqlite::new();
        let ask = |route, learner: Option<&str>, on| {
            run(answer_learner(
                get(route),
                learner,
                on,
                Some(&access),
                Some(&db),
            ))
        };
        assert_eq!(ask(Route::LearnerPreflight, None, false).status, 204);
        let off = ask(Route::LearnerGrants, Some("x"), false);
        assert_eq!(off.status, 503);
        assert!(off.body.contains(SHARING_OFF));
        assert_eq!(ask(Route::LearnerGrants, None, true).status, 401);
        let mine = ask(Route::LearnerGrants, Some("abc"), true);
        assert_eq!(mine.status, 200, "{}", mine.body);
        assert!(mine.body.contains(r#""experts":[]"#));
    }

    #[test]
    fn only_experts_open_the_learners_page() {
        let access = with_expert();
        let db = Sqlite::new();
        let page = |sub| {
            run(answer(
                get(Route::Learners),
                Ok(user(sub)),
                Some(&access),
                Some(&db),
            ))
        };
        // Appointed, but not past the expert agreement yet.
        let first = page("auth0|expert");
        assert_eq!(first.status, 403);
        assert!(first.body.contains(crate::asks::AGREE_FIRST));
        db.raw("INSERT INTO blue_eel_expert_asks (sub, agreed_at) VALUES ('auth0|expert', 1)")
            .unwrap();
        assert_eq!(page("auth0|expert").status, 200);
        assert_eq!(page("auth0|parent").status, 403);
        assert_eq!(
            ask(get(Route::Learners), "auth0|expert", Some(&access)).status,
            503
        );
    }
}
