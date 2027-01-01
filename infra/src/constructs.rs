//! Constructs: building blocks that say what we mean ("cookbook is a web app
//! with sign-in") and expand to the provider resources that make it so.
//!
//! They hold no `terrars` types, so a stack can be tested without
//! serializing it, and the typed bindings under them can be swapped (decision
//! 0007, A1 or A2) without touching them.

/// A web app served from a Cloudflare Pages project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebApp {
    /// The monorepo project, such as `cookbook`. Used for resource names.
    pub project: String,
    /// The Cloudflare Pages project name, which is also its `pages.dev`
    /// subdomain: a resource ID such as `jhr-sv-p1-k7m2x9qa` for a new
    /// project (NAM-202), or `jimhillr-{project}` for one made before that
    /// rule (NAM-207, FT-006).
    pub pages_project: String,
    /// The Auth0 application it signs in with, if any.
    pub sign_in: Option<Auth0App>,
    /// Whether Cloudflare Web Analytics is on for the production site.
    pub web_analytics: bool,
    /// The site's own `jimhillr.com` host (a Pages host in `zones.rs`),
    /// such as `cookbook.jimhillr.com`, once it has moved there. Its
    /// `pages.dev` address keeps working beside it.
    pub custom_host: Option<String>,
}

impl WebApp {
    /// A web app whose Pages project has the old `jimhillr-{project}` name
    /// (NAM-207). A new one names its Pages project by a resource ID with
    /// [`WebApp::pages_project_id`].
    pub fn new(project: &str) -> Self {
        Self {
            project: project.to_string(),
            pages_project: legacy_pages_project(project),
            sign_in: None,
            web_analytics: false,
            custom_host: None,
        }
    }

    /// Name the Pages project by its resource ID (NAM-202), such as
    /// `jhr-sv-p1-k7m2x9qa` from `chores resource-id new --type sv`. The
    /// same ID is the `name` in the project's `wrangler.toml`, the one
    /// config line NAM-204 allows it in, and its `pages.dev` host, origins
    /// and Auth0 callback URLs follow it. A test checks it is a well-formed
    /// `sv` resource ID.
    pub fn pages_project_id(mut self, id: &str) -> Self {
        self.pages_project = id.to_string();
        self
    }

    /// Turn on Cloudflare Web Analytics for the production site.
    pub fn web_analytics(mut self) -> Self {
        self.web_analytics = true;
        self
    }

    /// Serve the site at its own host, such as `cookbook.jimhillr.com`
    /// (SUB-002 in standards/docs/subdomains.md), which then is its
    /// production host.
    pub fn at_host(mut self, host: &str) -> Self {
        self.custom_host = Some(host.to_string());
        self
    }

    /// The Pages project's own host, `<pages project>.pages.dev`, which
    /// keeps answering after the site moves to its own host.
    pub fn pages_host(&self) -> String {
        format!("{}.pages.dev", self.pages_project)
    }

    /// The production host: the site's own host once it has one, else
    /// its `pages.dev` host.
    pub fn production_host(&self) -> String {
        self.custom_host
            .clone()
            .unwrap_or_else(|| self.pages_host())
    }

    /// Sign in with an Auth0 application.
    pub fn sign_in(mut self, app: Auth0App) -> Self {
        self.sign_in = Some(app);
        self
    }

    /// The production origin, `https://<production host>`.
    pub fn production_origin(&self) -> String {
        format!("https://{}", self.production_host())
    }

    /// Where people may sign in: production, then the `pages.dev` origin
    /// while a moved site still answers there. Never a preview wildcard or
    /// localhost: a preview is built from a branch nobody has reviewed, and
    /// any program on someone's computer can listen on a port, so either
    /// could collect a real person's sign-in. Tests that sign in on
    /// localhost use a pretend Auth0 (`cookbook/web/tests/pretend-auth0.ts`).
    pub fn origins(&self) -> Vec<String> {
        let mut origins = vec![self.production_origin()];
        if self.custom_host.is_some() {
            origins.push(format!("https://{}", self.pages_host()));
        }
        origins
    }

    /// The OAuth callback URLs: each origin plus `/`, which is what
    /// `auth_sdk::redirect::redirect_url_for_origin` sends.
    pub fn callback_urls(&self) -> Vec<String> {
        self.origins()
            .into_iter()
            .map(|o| format!("{o}/"))
            .collect()
    }
}

/// The Pages project name a project got before resource IDs (NAM-207):
/// `jimhillr-{project}` with `_` as `-`, such as `jimhillr-bear-down`.
pub fn legacy_pages_project(project: &str) -> String {
    format!("jimhillr-{}", project.replace('_', "-"))
}

/// Whether `name` is a resource ID of the two-letter `kind` (NAM-202):
/// `jhr-<kind>-<lifecycle>-<id>`, with a lifecycle code from NAM-209 and 8
/// characters of lowercase Crockford base32 (no `i`, `l`, `o` or `u`).
pub fn is_resource_id(name: &str, kind: &str) -> bool {
    const LIFECYCLES: [&str; 5] = ["p1", "p2", "s", "d", "l"];
    let parts: Vec<&str> = name.split('-').collect();
    let [jhr, k, lifecycle, id] = parts.as_slice() else {
        return false;
    };
    *jhr == "jhr"
        && *k == kind
        && LIFECYCLES.contains(lifecycle)
        && id.len() == 8
        && id
            .chars()
            .all(|c| c.is_ascii_digit() || (c.is_ascii_lowercase() && !"ilou".contains(c)))
}

/// An Auth0 application that already exists and is imported by client ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Auth0App {
    /// The client ID, which is also the import ID.
    pub client_id: String,
    /// The application's name in Auth0, which the sign-in page shows as
    /// `${clientName}` ("Continue to Cookbook"), so it is the product's own
    /// name as people know it. Renaming it keeps the client ID.
    pub name: String,
}

impl Auth0App {
    /// An existing application, brought under IaC with an `import` block.
    pub fn import(client_id: &str, name: &str) -> Self {
        Self {
            client_id: client_id.to_string(),
            name: name.to_string(),
        }
    }
}

/// A project's management app Auth0 API, and for apps that still use Auth0
/// roles, its permission and manager role (decision 0018, item 6).
///
/// Each project gets its own Auth0 API (`https://jimhillr-{project}-manage.pages.dev/api`).
/// [`ManagementApi::new`] adds the permission `manage:{project}` and role
/// `{project}-manager` (Cookbook, until it moves to the shared access
/// pattern). [`ManagementApi::audience_only`] makes the API a token audience
/// and nothing else, because the app checks who may do what against its own
/// `authz/schema.zed` (auth_sdk decisions 0001 and 0002). The `auth0` stack
/// attaches a shared Post-Login Action requiring multi-factor sign-in for any
/// sign-in that asks for a management API's audience, and for anyone holding
/// a manager role. Who holds a role names a person, so role assignments stay
/// in the Auth0 dashboard and never enter git.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagementApi {
    /// The monorepo project, such as `cookbook`. Used for Terraform resource IDs.
    pub project: String,
    /// The Auth0 API display name, `{project}-manage`.
    pub api_name: String,
    /// The Auth0 API identifier (the JWT `aud` claim).
    pub identifier: String,
    /// The API's Auth0 permission and manager role, if the app still uses
    /// Auth0 roles. `None` for an audience-only API.
    pub role: Option<ManagerRole>,
    /// The origins the management app is served from, such as
    /// `https://manage.<site>.jimhillr.com`, the canonical one first. When
    /// any is set, the `auth0` stack makes the app's own single-page
    /// application, signing in only there: no preview wildcard and no
    /// localhost. A second origin is a host the app is moving from, kept
    /// until nothing uses it (infra/docs/plans/2026-12-workers-dev-off.md).
    pub app_origins: Vec<String>,
    /// The product's own app, when it also signs adults in for this API:
    /// Blue Eel, where a guardian starts a timed learner session (sparkhill
    /// decision 0006 item 4). It gets its own single-page application.
    pub product_app: Option<ProductApp>,
    /// Whether the app is for anyone with an account, and not for managers:
    /// its sign-ins skip the Post-Login Actions that ask for a second
    /// factor and put a verified email in the token.
    pub for_anyone: bool,
}

/// A product app that signs adults in for its management API, on its own
/// production origins only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductApp {
    /// The Auth0 application's name, which the sign-in page shows
    /// ("Continue to Blue Eel").
    pub name: String,
    /// Its origins, canonical first, without a trailing slash.
    pub origins: Vec<String>,
    /// The path on each origin that Auth0 sends people back to, `/` unless
    /// [`ManagementApi::signing_in_at`] says otherwise.
    pub callback_path: String,
    /// The product's app to install, if it has one, which signs people in
    /// with this same application, back to its own addresses.
    pub installed: Option<NativeApp>,
}

/// A product's app installed on a device. The system's browser signs the
/// person in and comes back to the app itself (RFC 8252): on a computer it
/// listens on `127.0.0.1` for that one sign-in (`auth_sdk`'s
/// `native::loopback`), and a tablet opens it by an address of its own
/// (`native::app_link`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeApp {
    /// The scheme of that address, which is the app's identifier.
    pub scheme: String,
}

impl NativeApp {
    /// The ports the app tries, in order: `DEFAULT_PORTS` in
    /// `auth_sdk/src/native/loopback.rs`. Auth0 takes no wildcard port.
    pub const PORTS: [u16; 4] = [53682, 53683, 53684, 53685];

    /// Where the browser brings the sign-in back to.
    pub fn callbacks(&self) -> Vec<String> {
        self.addresses("callback")
    }

    /// Where the browser ends up once it is signed out of Auth0 again.
    pub fn logout_urls(&self) -> Vec<String> {
        self.addresses("signed-in")
    }

    fn addresses(&self, name: &str) -> Vec<String> {
        let mut all = Self::PORTS
            .map(|port| format!("http://127.0.0.1:{port}/{name}"))
            .to_vec();
        all.push(format!("{}://{name}", self.scheme));
        all
    }
}

/// An Auth0 permission on a management API and the role that holds it
/// (decision 0018, item 6), retired as each app moves to the shared access
/// pattern (auth_sdk decision 0001, phase 5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagerRole {
    /// The permission name, `manage:{project}`.
    pub permission: String,
    /// Human description of the permission.
    pub permission_description: String,
    /// The Auth0 role name, `{project}-manager`.
    pub role_name: String,
    /// Human description of the role.
    pub role_description: String,
}

impl ManagementApi {
    /// A management API with an Auth0 permission and manager role, following
    /// the naming rules of decision 0018.
    pub fn new(project: &str, permission_description: &str, role_description: &str) -> Self {
        let slug = project.replace('_', "-");
        Self {
            role: Some(ManagerRole {
                permission: format!("manage:{slug}"),
                permission_description: permission_description.to_string(),
                role_name: format!("{slug}-manager"),
                role_description: role_description.to_string(),
            }),
            ..Self::audience_only(project)
        }
    }

    /// A management API that is only a token audience: no Auth0 permission
    /// and no role, as auth_sdk decision 0001 item 1 asks. The app decides
    /// who may do what from its `authz/schema.zed`.
    pub fn audience_only(project: &str) -> Self {
        let slug = project.replace('_', "-");
        Self {
            project: project.to_string(),
            api_name: format!("{slug}-manage"),
            identifier: format!("https://jimhillr-{slug}-manage.pages.dev/api"),
            role: None,
            app_origins: Vec::new(),
            product_app: None,
            for_anyone: false,
        }
    }

    /// The API of an app anyone may sign in to (Cued), a token audience and
    /// nothing else: the app sees only an account's ID, never its email.
    pub fn for_anyone(project: &str, identifier: &str) -> Self {
        Self {
            api_name: project.replace('_', "-"),
            for_anyone: true,
            ..Self::audience_only(project).identified_by(identifier)
        }
    }

    /// The Terraform resource ID of its API.
    pub fn api_tf_id(&self) -> String {
        let kind = if self.for_anyone { "api" } else { "manage" };
        format!("{}_{kind}", self.project)
    }

    /// Serve the management app from `origin` (no trailing slash), which
    /// gives it its own Auth0 application. Call it again for each more
    /// origin the app answers on, canonical first.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "no management app signs in today; each product app signs in for its own (standards decision 0044)"
        )
    )]
    pub fn served_at(mut self, origin: &str) -> Self {
        self.app_origins
            .push(origin.trim_end_matches('/').to_string());
        self
    }

    /// Name the API `identifier` instead of the default. Auth0 only compares
    /// it as text, and can never change it, so a new app picks one on its own
    /// API host (Bear Down).
    pub fn identified_by(mut self, identifier: &str) -> Self {
        self.identifier = identifier.to_string();
        self
    }

    /// Let the product's own app, `name`, sign adults in for this API from
    /// `origins` (canonical first), with its own Auth0 application.
    pub fn product_app(mut self, name: &str, origins: &[&str]) -> Self {
        self.product_app = Some(ProductApp {
            name: name.to_string(),
            origins: origins
                .iter()
                .map(|o| o.trim_end_matches('/').to_string())
                .collect(),
            callback_path: "/".to_string(),
            installed: None,
        });
        self
    }

    /// Send the product app's sign-ins back to the page at `path` instead of
    /// the site's root, so no other page carries sign-in code (Bear Down).
    pub fn signing_in_at(mut self, path: &str) -> Self {
        if let Some(app) = &mut self.product_app {
            app.callback_path = path.to_string();
        }
        self
    }

    /// Let the product's installed app sign adults in too, with the product
    /// app's own Auth0 application: the free plan has ten, all in use, and
    /// both ask for the same thing and hold no secret. `scheme` is the
    /// app's identifier, which a tablet opens it by.
    pub fn installed_too(mut self, scheme: &str) -> Self {
        if let Some(app) = &mut self.product_app {
            app.installed = Some(NativeApp {
                scheme: scheme.to_string(),
            });
        }
        self
    }

    /// The Auth0 application's name, `{project}-manage`, like the API.
    pub fn client_name(&self) -> String {
        self.api_name.clone()
    }
}

/// A prerendered site whose edge Worker signs people in with the shared
/// jimhillr account, so it can read one person's flags (auth_sdk
/// decision 0007 item 3, `auth_sdk_edge_flags::signin`). It gets its own
/// Auth0 application: a public client (no secret; PKCE proves the
/// sign-in) that signs in only at the site's own callback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EdgeSignIn {
    /// The monorepo project, such as `www`. Used for resource IDs.
    pub project: String,
    /// The Auth0 application's name, which the sign-in page shows.
    pub name: String,
    /// The site's origin, no trailing slash, such as
    /// `https://www.jimhillr.com`.
    pub origin: String,
}

impl EdgeSignIn {
    /// The site `project`, served at `origin`, signing in as `name`.
    pub fn new(project: &str, name: &str, origin: &str) -> Self {
        Self {
            project: project.to_string(),
            name: name.to_string(),
            origin: origin.trim_end_matches('/').to_string(),
        }
    }

    /// The one callback Auth0 may send a code to: `signin::CALLBACK`.
    pub fn callback_url(&self) -> String {
        format!("{}/auth/callback", self.origin)
    }

    /// Where Auth0 may return after signing out: the site's home page.
    pub fn logout_url(&self) -> String {
        format!("{}/", self.origin)
    }
}

/// A self-hosted Cloudflare Zero Trust Access application protecting an
/// internal hostname (such as `pane`), with optional public bypass paths such
/// as `/version.json` for post-deploy introspection (deploy decision 0002).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessApp {
    /// The monorepo project, such as `pane`. Used for Terraform resource IDs.
    pub project: String,
    /// Display name in Cloudflare Zero Trust Access, such as `jimhillr-pane`.
    pub name: String,
    /// Hostname protected by Access, such as `jimhillr-pane.jim-hill-r.workers.dev`.
    pub domain: String,
    /// More hosts the same Worker answers on, protected by the same
    /// application with the same paths (infra/docs/plans/2026-12-workers-dev-off.md).
    pub also_at: Vec<String>,
    /// Cloudflare Zero Trust team subdomain (the `<team>` in
    /// `<team>.cloudflareaccess.com`).
    pub team: String,
    /// Session duration for issued Access tokens (for example `"24h"`).
    pub session_duration: String,
    /// Exact paths under `domain` that bypass Access (for example
    /// `"/version.json"`).
    pub bypass_paths: Vec<String>,
    /// Paths under `domain` that Access protects, for an app that guards
    /// only part of a Worker (such as secret management's `/admin`). Empty
    /// protects the whole host.
    pub protected_paths: Vec<String>,
    /// The ID of an application made by hand before it was code, imported
    /// so OpenTofu adopts it (its AUD tag stays the same) instead of making
    /// a second one.
    pub existing: Option<String>,
}

impl AccessApp {
    /// A self-hosted Access application with a 24-hour session duration.
    pub fn new(project: &str, name: &str, domain: &str, team: &str) -> Self {
        Self {
            project: project.to_string(),
            name: name.to_string(),
            domain: domain.to_string(),
            also_at: Vec::new(),
            team: team.to_string(),
            session_duration: "24h".to_string(),
            bypass_paths: Vec::new(),
            protected_paths: Vec::new(),
            existing: None,
        }
    }

    /// Protect only this path under `domain` (and what is below it); call
    /// again for more paths.
    pub fn protect_path(mut self, path: &str) -> Self {
        self.protected_paths.push(path.to_string());
        self
    }

    /// Adopt the application with this ID, made by hand, instead of
    /// creating one.
    pub fn import(mut self, app_id: &str) -> Self {
        self.existing = Some(app_id.to_string());
        self
    }

    /// Protect this other host of the same Worker too, such as its
    /// `<name>.jimhillr.com` host, with the same paths.
    pub fn also_at(mut self, host: &str) -> Self {
        self.also_at.push(host.to_string());
        self
    }

    /// Every host the application covers: `domain` first, then `also_at`.
    pub fn hosts(&self) -> Vec<&str> {
        std::iter::once(self.domain.as_str())
            .chain(self.also_at.iter().map(String::as_str))
            .collect()
    }

    /// Full `host + path` URIs Access protects on every host: just the
    /// host when the whole host is protected.
    pub fn protected_uris(&self) -> Vec<String> {
        if self.protected_paths.is_empty() {
            return self.hosts().into_iter().map(str::to_string).collect();
        }
        self.hosts()
            .into_iter()
            .flat_map(|host| {
                self.protected_paths
                    .iter()
                    .map(move |p| format!("{host}{p}"))
            })
            .collect()
    }

    /// Add a public path under `domain` that bypasses Access (for example
    /// `"/version.json"`).
    pub fn bypass_path(mut self, path: &str) -> Self {
        self.bypass_paths.push(path.to_string());
        self
    }

    /// Full `host + path` URIs for every bypassed path on every host.
    pub fn bypass_uris(&self) -> Vec<String> {
        self.hosts()
            .into_iter()
            .flat_map(|host| self.bypass_paths.iter().map(move |p| format!("{host}{p}")))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_project_follows_the_naming_rule() {
        assert_eq!(WebApp::new("cookbook").pages_project, "jimhillr-cookbook");
        assert_eq!(WebApp::new("bear_down").pages_project, "jimhillr-bear-down");
    }

    #[test]
    fn a_resource_id_names_the_pages_project_and_its_hosts() {
        let app = WebApp::new("cued").pages_project_id("jhr-sv-p1-k7m2x9qa");
        assert_eq!(app.project, "cued");
        assert_eq!(app.pages_host(), "jhr-sv-p1-k7m2x9qa.pages.dev");
        assert_eq!(
            app.callback_urls(),
            vec!["https://jhr-sv-p1-k7m2x9qa.pages.dev/",]
        );
        let moved = app.at_host("cued.jimhillr.com");
        assert_eq!(
            moved.origins(),
            vec![
                "https://cued.jimhillr.com",
                "https://jhr-sv-p1-k7m2x9qa.pages.dev",
            ]
        );
    }

    #[test]
    fn resource_ids_follow_nam_202() {
        assert!(is_resource_id("jhr-sv-p1-k7m2x9qa", "sv"));
        assert!(is_resource_id("jhr-sv-s-0123abcd", "sv"));
        assert!(!is_resource_id("jhr-db-p1-k7m2x9qa", "sv"));
        assert!(!is_resource_id("jhr-sv-p3-k7m2x9qa", "sv"));
        assert!(!is_resource_id("jhr-sv-p1-k7m2x9q", "sv"));
        assert!(!is_resource_id("jhr-sv-p1-k7m2x9qo", "sv"));
        assert!(!is_resource_id("jhr-sv-p1-K7M2X9QA", "sv"));
        assert!(!is_resource_id("jimhillr-cookbook", "sv"));
    }

    #[test]
    fn origins_are_production_only() {
        assert_eq!(
            WebApp::new("cookbook").origins(),
            vec!["https://jimhillr-cookbook.pages.dev",]
        );
    }

    #[test]
    fn callback_urls_are_origins_with_a_trailing_slash() {
        assert_eq!(
            WebApp::new("cookbook").callback_urls(),
            vec!["https://jimhillr-cookbook.pages.dev/",]
        );
    }

    #[test]
    fn a_moved_site_keeps_its_pages_dev_origin() {
        let app = WebApp::new("cookbook").at_host("cookbook.jimhillr.com");
        assert_eq!(app.production_host(), "cookbook.jimhillr.com");
        assert_eq!(app.pages_host(), "jimhillr-cookbook.pages.dev");
        assert_eq!(
            app.origins(),
            vec![
                "https://cookbook.jimhillr.com",
                "https://jimhillr-cookbook.pages.dev",
            ]
        );
    }

    #[test]
    fn management_api_follows_decision_0018_naming() {
        let api = ManagementApi::new("cookbook", "Curate recipes", "Cookbook curator");
        assert_eq!(api.api_name, "cookbook-manage");
        assert_eq!(
            api.identifier,
            "https://jimhillr-cookbook-manage.pages.dev/api"
        );
        let role = api
            .role
            .as_ref()
            .map(|r| (r.permission.as_str(), r.role_name.as_str()));
        assert_eq!(role, Some(("manage:cookbook", "cookbook-manager")));

        let underscored = ManagementApi::new("bear_down", "Manage bear down", "Manager");
        assert_eq!(underscored.api_name, "bear-down-manage");
        assert_eq!(
            underscored.identifier,
            "https://jimhillr-bear-down-manage.pages.dev/api"
        );
        let role = underscored
            .role
            .as_ref()
            .map(|r| (r.permission.as_str(), r.role_name.as_str()));
        assert_eq!(role, Some(("manage:bear-down", "bear-down-manager")));
    }

    #[test]
    fn audience_only_api_has_no_permission_or_role() {
        let api = ManagementApi::audience_only("blue_eel");
        assert_eq!(api.api_name, "blue-eel-manage");
        assert_eq!(
            api.identifier,
            "https://jimhillr-blue-eel-manage.pages.dev/api"
        );
        assert_eq!(api.role, None);
        assert!(api.app_origins.is_empty());
    }

    #[test]
    fn served_at_drops_a_trailing_slash() {
        let api = ManagementApi::audience_only("blue_eel").served_at("https://example.dev/");
        assert_eq!(api.app_origins, ["https://example.dev"]);
        assert_eq!(api.client_name(), "blue-eel-manage");
    }

    #[test]
    fn access_app_builds_bypass_uris_from_domain_and_paths() {
        let app = AccessApp::new(
            "pane",
            "jimhillr-pane",
            "jimhillr-pane.jim-hill-r.workers.dev",
            "jimhillr",
        )
        .bypass_path("/version.json");
        assert_eq!(app.session_duration, "24h");
        assert_eq!(
            app.bypass_uris(),
            vec!["jimhillr-pane.jim-hill-r.workers.dev/version.json"]
        );
    }

    #[test]
    fn access_app_covers_every_host_it_is_also_at() {
        let app = AccessApp::new("m", "jimhillr-m", "m.example.dev", "jimhillr")
            .also_at("m.example.com")
            .protect_path("/a")
            .protect_path("/b")
            .bypass_path("/version.json");
        assert_eq!(app.hosts(), vec!["m.example.dev", "m.example.com"]);
        assert_eq!(
            app.protected_uris(),
            vec![
                "m.example.dev/a",
                "m.example.dev/b",
                "m.example.com/a",
                "m.example.com/b"
            ]
        );
        assert_eq!(
            app.bypass_uris(),
            vec!["m.example.dev/version.json", "m.example.com/version.json"]
        );
        let whole =
            AccessApp::new("p", "jimhillr-p", "p.example.dev", "jimhillr").also_at("p.example.com");
        assert_eq!(
            whole.protected_uris(),
            vec!["p.example.dev", "p.example.com"]
        );
    }
}
