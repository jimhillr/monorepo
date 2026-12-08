//! Constructs: building blocks that say what we mean ("cookbook is a web app
//! with sign-in") and expand to the provider resources that make it so.
//!
//! They hold no `terrars` types, so a stack can be tested without
//! serializing it, and the typed bindings under them can be swapped (decision
//! 0007, A1 or A2) without touching them.

/// The port `dx serve` uses for every web app (`web/Dioxus.toml`).
pub const DEV_PORT: u16 = 8080;

/// A web app served from a Cloudflare Pages project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebApp {
    /// The monorepo project, such as `cookbook`. Used for resource names.
    pub project: String,
    /// The Cloudflare Pages project name, `jimhillr-{project}`, which is
    /// also its `pages.dev` subdomain (AGENTS.md, FT-006).
    pub pages_project: String,
    /// The Auth0 application it signs in with, if any.
    pub sign_in: Option<Auth0App>,
    /// Whether Cloudflare Web Analytics is on for the production site.
    pub web_analytics: bool,
}

impl WebApp {
    /// A web app whose Pages project follows the `jimhillr-{project}` rule.
    pub fn new(project: &str) -> Self {
        Self {
            project: project.to_string(),
            pages_project: format!("jimhillr-{}", project.replace('_', "-")),
            sign_in: None,
            web_analytics: false,
        }
    }

    /// Turn on Cloudflare Web Analytics for the production site.
    pub fn web_analytics(mut self) -> Self {
        self.web_analytics = true;
        self
    }

    /// The production host, `<pages host>.pages.dev`.
    pub fn production_host(&self) -> String {
        format!("{}.pages.dev", self.pages_project)
    }

    /// Sign in with an Auth0 application.
    pub fn sign_in(mut self, app: Auth0App) -> Self {
        self.sign_in = Some(app);
        self
    }

    /// The production origin, `https://<pages host>.pages.dev`.
    pub fn production_origin(&self) -> String {
        format!("https://{}", self.production_host())
    }

    /// Every preview of this project. Pages previews are
    /// `<branch or hash>.<pages host>.pages.dev`, one level under the
    /// project, which is the one left-most wildcard level Auth0 allows.
    pub fn preview_origin(&self) -> String {
        format!("https://*.{}", self.production_host())
    }

    /// The origin `dx serve` uses.
    pub fn dev_origin(&self) -> String {
        format!("http://localhost:{DEV_PORT}")
    }

    /// Production, previews and localhost, in that order.
    pub fn origins(&self) -> Vec<String> {
        vec![
            self.production_origin(),
            self.preview_origin(),
            self.dev_origin(),
        ]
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

/// An Auth0 application that already exists and is imported by client ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Auth0App {
    /// The client ID, which is also the import ID.
    pub client_id: String,
    /// The application's name in the Auth0 dashboard.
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

/// A project's management app Auth0 API, permission and manager role
/// (decision 0018, item 6).
///
/// Each project gets its own Auth0 API (`https://jimhillr-{project}-manage.pages.dev/api`),
/// permission `manage:{project}` and role `{project}-manager`. The `auth0` stack
/// also attaches a shared Post-Login Action requiring multi-factor sign-in for
/// anyone holding any manager role. Who holds a role names a person, so role
/// assignments stay in the Auth0 dashboard and never enter git.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagementApi {
    /// The monorepo project, such as `cookbook`. Used for Terraform resource IDs.
    pub project: String,
    /// The Auth0 API display name, `{project}-manage`.
    pub api_name: String,
    /// The Auth0 API identifier (the JWT `aud` claim).
    pub identifier: String,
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
    /// A management API following the naming rules of decision 0018.
    pub fn new(project: &str, permission_description: &str, role_description: &str) -> Self {
        let slug = project.replace('_', "-");
        Self {
            project: project.to_string(),
            api_name: format!("{slug}-manage"),
            identifier: format!("https://jimhillr-{slug}-manage.pages.dev/api"),
            permission: format!("manage:{slug}"),
            permission_description: permission_description.to_string(),
            role_name: format!("{slug}-manager"),
            role_description: role_description.to_string(),
        }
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
    /// Cloudflare Zero Trust team subdomain (the `<team>` in
    /// `<team>.cloudflareaccess.com`).
    pub team: String,
    /// Session duration for issued Access tokens (for example `"24h"`).
    pub session_duration: String,
    /// Exact paths under `domain` that bypass Access (for example
    /// `"/version.json"`).
    pub bypass_paths: Vec<String>,
}

impl AccessApp {
    /// A self-hosted Access application with a 24-hour session duration.
    pub fn new(project: &str, name: &str, domain: &str, team: &str) -> Self {
        Self {
            project: project.to_string(),
            name: name.to_string(),
            domain: domain.to_string(),
            team: team.to_string(),
            session_duration: "24h".to_string(),
            bypass_paths: Vec::new(),
        }
    }

    /// Add a public path under `domain` that bypasses Access (for example
    /// `"/version.json"`).
    pub fn bypass_path(mut self, path: &str) -> Self {
        self.bypass_paths.push(path.to_string());
        self
    }

    /// Full `domain + path` URIs for every bypassed path.
    pub fn bypass_uris(&self) -> Vec<String> {
        self.bypass_paths
            .iter()
            .map(|p| format!("{}{}", self.domain, p))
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
    fn origins_cover_production_previews_and_localhost() {
        assert_eq!(
            WebApp::new("cookbook").origins(),
            vec![
                "https://jimhillr-cookbook.pages.dev",
                "https://*.jimhillr-cookbook.pages.dev",
                "http://localhost:8080",
            ]
        );
    }

    #[test]
    fn callback_urls_are_origins_with_a_trailing_slash() {
        assert_eq!(
            WebApp::new("cookbook").callback_urls(),
            vec![
                "https://jimhillr-cookbook.pages.dev/",
                "https://*.jimhillr-cookbook.pages.dev/",
                "http://localhost:8080/",
            ]
        );
    }

    #[test]
    fn preview_wildcard_is_one_left_most_level() {
        let preview = WebApp::new("cookbook").preview_origin();
        let host = preview.trim_start_matches("https://");
        assert_eq!(host.matches('*').count(), 1);
        assert!(host.starts_with("*."));
    }

    #[test]
    fn management_api_follows_decision_0018_naming() {
        let api = ManagementApi::new("cookbook", "Curate recipes", "Cookbook curator");
        assert_eq!(api.api_name, "cookbook-manage");
        assert_eq!(
            api.identifier,
            "https://jimhillr-cookbook-manage.pages.dev/api"
        );
        assert_eq!(api.permission, "manage:cookbook");
        assert_eq!(api.role_name, "cookbook-manager");

        let underscored = ManagementApi::new("bear_down", "Manage bear down", "Manager");
        assert_eq!(underscored.api_name, "bear-down-manage");
        assert_eq!(
            underscored.identifier,
            "https://jimhillr-bear-down-manage.pages.dev/api"
        );
        assert_eq!(underscored.permission, "manage:bear-down");
        assert_eq!(underscored.role_name, "bear-down-manager");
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
}
