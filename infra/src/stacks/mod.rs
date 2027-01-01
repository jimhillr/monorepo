//! Stacks: one OpenTofu root module each, synthesized to `out/<name>/`.
//!
//! Each stack has its own state and credentials, so a PR plan for one stack
//! needs only that vendor's read-only token.

pub mod auth0;
pub mod auth0_branding;
pub mod auth0_mfa;
pub mod auth0_passkeys;
pub mod billing_alert;
pub mod cloudflare;
pub mod email_routing;
pub mod email_sending;
pub mod github;
pub mod old_links;
pub mod rate_limit;
pub mod worker_paths;
pub mod zones;

use crate::constructs::{
    AccessApp, Auth0App, EdgeSignIn, ManagementApi, WebApp, legacy_pages_project,
};
use crate::synth::Synth;

/// Every web app on Cloudflare Pages, and what it uses. This is the source
/// of truth for the stacks below; a test checks it against every
/// `wrangler.toml` and `DEPLOY_URL` in the repo.
pub fn web_apps() -> Vec<WebApp> {
    vec![
        // A new web app names its Pages project by a resource ID (NAM-202):
        // `WebApp::new("name").pages_project_id("jhr-sv-p1-...")`, with the ID
        // from `chores resource-id new` as `name` in its `wrangler.toml`.
        // Jim, 2026-12-13: "move everything" to `<name>.jimhillr.com`.
        WebApp::new("bear_down")
            .web_analytics()
            .at_host("bear-down.jimhillr.com"),
        WebApp::new("cahokia")
            .sign_in(Auth0App::import(
                "6CHDECRfCsyYdCFq1hwqKNwCHxxmum3E",
                "Cahokia",
            ))
            .web_analytics()
            .at_host("cahokia.jimhillr.com"),
        // Jim, 2026-12-13: "move everything" to `<name>.jimhillr.com`.
        WebApp::new("controlled_chaos")
            .web_analytics()
            .at_host("controlled-chaos.jimhillr.com"),
        // Jim, 2026-12-13: "move everything" to `<name>.jimhillr.com`.
        WebApp::new("cookbook")
            .sign_in(Auth0App::import(
                "savzmZnyHcvewGkQX8aaInwPFonC9k2x",
                "Cookbook",
            ))
            .web_analytics()
            .at_host("cookbook.jimhillr.com"),
        WebApp::new("design_system").web_analytics(),
        // Jim's personal site collects nothing: no Web Analytics (me/docs/threat.toml).
        WebApp::new("me").at_host("me.jimhillr.com"),
        // The public jimhillr site (jimhillr/www) is not here: the
        // jimhillr-www Worker serves it on www.jimhillr.com (zones.rs,
        // `Target::WorkerRoute`), and its old Pages project is retired.
        // pane is not here: it is a Worker with static assets on
        // workers.dev (pane/cloudflare), where Web Analytics can't be
        // auto-installed, and it sits behind Cloudflare Access for one person.
        // Jim, 2026-12-28: "Can we make a website for psy ents". A children's
        // site: no Web Analytics (psy_ents/docs/threat.toml).
        WebApp::new("psy_ents")
            .pages_project_id("jhr-sv-p1-npjpgx6t")
            .at_host("psy-ents.jimhillr.com"),
        // Jim, 2026-12-13: "move everything", Blue Eel first.
        WebApp::new("sparkhill")
            .web_analytics()
            .at_host("sparkhill.jimhillr.com"),
        // Blue Eel is not here: its API Worker serves it (zones.rs,
        // `Target::WorkerRoute`), and its old Pages project is retired.
    ]
}

/// The Pages project serving `project`'s web app: its resource ID when
/// [`web_apps`] names it by one (NAM-202), else its old
/// `jimhillr-{project}` name, as for the `www` project's Pages project,
/// which a Worker route now sits over.
pub fn pages_project(project: &str) -> String {
    web_apps()
        .into_iter()
        .find(|app| app.project == project)
        .map_or_else(|| legacy_pages_project(project), |app| app.pages_project)
}

/// Blue Eel's installed app, as the stores and Android know it. It never
/// changes (sparkhill decision 0009 item 9).
const BLUE_EEL_APP: &str = "com.jimhillr.ajm4nd0cm";

/// Every project's management app Auth0 API: a permission and manager role
/// for apps still on decision 0018 item 6, a token audience only for apps
/// on the shared access pattern (auth_sdk decisions 0001 and 0002).
pub fn management_apis() -> Vec<ManagementApi> {
    vec![
        ManagementApi::new(
            "cookbook",
            "Curate recipes, plans and cooking logs in the cookbook management app",
            "App manager (curator) for the cookbook management app (decision 0018)",
        ),
        // Blue Eel's API, the Worker in sparkhill/blue_eel_manage_worker at
        // api.blue-eel.jimhillr.com (cost decision 0005). Who may do what is
        // in sparkhill/authz/schema.zed (sparkhill decision 0002), never
        // Auth0. Its management app, and that app's own sign-in, are gone:
        // every page, the experts' included, is in Blue Eel (standards
        // decision 0044 item 6), which signs adults in with the one below.
        ManagementApi::audience_only("blue_eel")
            // Blue Eel itself, where a guardian signs in to start a timed
            // learner session (sparkhill decision 0006 item 4). The app ships
            // it switched off until the lawyer review (HUM-EQXE).
            .product_app("Blue Eel", &["https://blue-eel.jimhillr.com"])
            // And its installed app (sparkhill decision 0009 item 3), by
            // the identifier in sparkhill/blue_eel/Dioxus.toml.
            .installed_too(BLUE_EEL_APP),
        // Bear Down's admin routes, in its live Worker (bear_down/live). Who
        // may do what is in bear_down/authz and Bear Down's own database,
        // never Auth0. Fans never sign in; its admin and testers do, in the
        // one app (standards decision 0044). The identifier is
        // AUTH0_AUDIENCE in bear_down/live/wrangler.toml.
        ManagementApi::audience_only("bear_down")
            .identified_by("https://api.bear-down.jimhillr.com/admin")
            // Only the admin page signs in, so only it holds sign-in code:
            // fans' pages load none.
            .product_app("Bear Down", &["https://bear-down.jimhillr.com"])
            .signing_in_at("/admin"),
        // Cued's API, in its own Worker (cued/worker). Anyone with an
        // account signs in, and each sees only their own lists and their
        // partner's.
        ManagementApi::for_anyone("cued", "https://cued.jimhillr.com/api")
            .product_app("Cued", &["https://cued.jimhillr.com"]),
    ]
}

/// Prerendered sites whose edge Worker signs people in for per-user flags
/// (auth_sdk decision 0007 item 3), each with its own Auth0 application.
/// The client ID is public; the site's Worker gets it as a plain var.
pub fn edge_sign_ins() -> Vec<EdgeSignIn> {
    vec![
        // The jimhillr site (jimhillr/www_worker), first to move off the
        // `/preview` Access path (jimhillr/issues/flags-personas-6-www-off-preview.md).
        EdgeSignIn::new("www", "jimhillr.com", "https://www.jimhillr.com"),
    ]
}

/// Internal tools protected by Cloudflare Zero Trust Access.
pub fn access_apps() -> Vec<AccessApp> {
    vec![
        AccessApp::new(
            "pane",
            "jimhillr-pane",
            "jimhillr-pane.jim-hill-r.workers.dev",
            "jimhillr",
        )
        .also_at("pane.jimhillr.com")
        .bypass_path("/version.json")
        // Jobs push their health reports here with a GitHub Actions OIDC
        // token, which the Worker checks instead (pane decision 0003 point 4).
        .bypass_path("/api/reports"),
        // Secret management's approval and session pages (secrets/service,
        // `/admin/*`). Made by hand on 2026-12-01 and adopted here (security
        // rule 8); the import keeps its AUD tag, which secret management's
        // ACCESS_AUD var checks. Its old email policy is replaced by the
        // account-member policy every AccessApp gets.
        AccessApp::new(
            "secrets_admin",
            "jimhillr-secrets admin",
            "jimhillr-secrets.jim-hill-r.workers.dev",
            "jimhillr",
        )
        .also_at("secrets.jimhillr.com")
        .protect_path("/admin")
        .import("755c94fb-a4aa-4c63-8f01-5b3249ff2271"),
        // The merger's gate state (forge/merger): repo state, commit
        // messages and author emails, so never public (security rule 1).
        // Its webhook, lease and report routes stay outside Access; they
        // check their own signatures.
        AccessApp::new(
            "forge_merger",
            "jimhillr-forge-merger",
            "jimhillr-forge-merger.jim-hill-r.workers.dev",
            "jimhillr",
        )
        .also_at("forge-merger.jimhillr.com")
        .protect_path("/v1/coordinator")
        .protect_path("/v1/parity"),
        // forge's Git LFS store (forge/lfs_worker, forge decision 0021
        // point 4): Jim reads and writes big files under /jim, and the
        // Worker checks the Access JWT again. /ci (CI OIDC tokens) and the
        // status paths stay outside Access; they check their own proof or
        // say nothing private.
        AccessApp::new(
            "forge_lfs",
            "jimhillr-forge-lfs",
            "forge-lfs.jimhillr.com",
            "jimhillr",
        )
        .protect_path("/jim"),
        // The jimhillr site's preview sign-in (jimhillr/www_worker): a
        // previewer signs in here, and the edge Worker shows them flagged
        // parts in `preview` on every page (standards decision 0018,
        // amendment of 2026-12-12). The rest of the site stays public.
        AccessApp::new(
            "www_preview",
            "jimhillr-www preview",
            "www.jimhillr.com",
            "jimhillr",
        )
        .protect_path("/preview"),
    ]
}

/// Every stack, synthesized.
pub fn all() -> anyhow::Result<Vec<Synth>> {
    let apps = web_apps();
    let management = management_apis();
    let access = access_apps();
    Ok(vec![
        auth0::synth(&apps, &management, &edge_sign_ins())?,
        cloudflare::synth(&apps, &access)?,
        github::synth()?,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    /// Every `wrangler.toml` in the repo, with its path.
    fn wranglers_in_repo() -> anyhow::Result<Vec<(PathBuf, toml::Table)>> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut found = Vec::new();
        let mut dirs = vec![root];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir)? {
                let path = entry?.path();
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default();
                if path.is_dir() {
                    if !name.starts_with('.') && name != "target" && name != "node_modules" {
                        dirs.push(path);
                    }
                    continue;
                }
                if name == "wrangler.toml" {
                    let wrangler: toml::Table = std::fs::read_to_string(&path)?.parse()?;
                    found.push((path, wrangler));
                }
            }
        }
        Ok(found)
    }

    /// Bear Down's API is the one its live Worker checks tokens for, and its
    /// sign-in returns people only to the live site.
    #[test]
    fn bear_downs_api_is_the_one_its_worker_checks() -> anyhow::Result<()> {
        let apis = management_apis();
        let api = apis.iter().find(|a| a.project == "bear_down");
        let api = api.ok_or_else(|| anyhow::anyhow!("no API for bear_down"))?;
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../bear_down/live/wrangler.toml");
        let wrangler: toml::Table = std::fs::read_to_string(path)?.parse()?;
        let vars = &wrangler["vars"];
        assert_eq!(vars["AUTH0_AUDIENCE"].as_str(), Some(&*api.identifier));
        assert_eq!(api.role, None);
        let app = api.product_app.as_ref();
        let app = app.ok_or_else(|| anyhow::anyhow!("no application for bear_down"))?;
        assert_eq!(app.name, "Bear Down");
        assert_eq!(app.callback_path, "/admin");
        assert_eq!(
            Some(app.origins.join(" ").as_str()),
            vars["ALLOWED_ORIGIN"].as_str()
        );
        Ok(())
    }

    /// Cued's API is the one its Worker checks tokens for.
    #[test]
    fn cueds_api_is_the_one_its_worker_checks() -> anyhow::Result<()> {
        let apis = management_apis();
        let api = apis.iter().find(|a| a.project == "cued");
        let api = api.ok_or_else(|| anyhow::anyhow!("no API for cued"))?;
        // Its Worker and its web app both build the audience from this file.
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cued/docs/product.toml");
        let product: toml::Table = std::fs::read_to_string(path)?.parse()?;
        let site = format!(
            "https://{}",
            product["site_host"].as_str().unwrap_or_default()
        );
        assert_eq!(api.identifier, format!("{site}/api"));
        assert_eq!(
            api.product_app.as_ref().map(|app| app.origins.clone()),
            Some(vec![site])
        );
        assert!(api.for_anyone && api.role.is_none());
        Ok(())
    }

    fn wrangler_name(wrangler: &toml::Table) -> String {
        wrangler
            .get("name")
            .and_then(|n| n.as_str())
            .unwrap_or_default()
            .to_string()
    }

    /// `(pages project, DEPLOY_URL host)` for every `wrangler.toml` in the
    /// repo that deploys a Pages project, such as
    /// `("jimhillr-me", "jimhillr-me.pages.dev")`.
    fn pages_projects_in_repo() -> anyhow::Result<Vec<(String, String)>> {
        let mut found = Vec::new();
        for (path, wrangler) in wranglers_in_repo()? {
            if wrangler.get("pages_build_output_dir").is_none() {
                continue;
            }
            let project = wrangler_name(&wrangler);
            let mise = path.with_file_name("mise.toml");
            let mise = std::fs::read_to_string(&mise).unwrap_or_default();
            let host = mise
                .lines()
                .find_map(|l| l.trim().strip_prefix("DEPLOY_URL = \"https://"))
                .and_then(|l| l.strip_suffix('"'))
                .unwrap_or_default()
                .to_string();
            found.push((project, host));
        }
        found.sort();
        Ok(found)
    }

    /// Every Worker host serves a Worker the repo deploys: a custom domain
    /// for a Worker that doesn't exist fails the apply.
    #[test]
    fn worker_hosts_serve_workers_in_the_repo() -> anyhow::Result<()> {
        let workers: Vec<String> = wranglers_in_repo()?
            .iter()
            .filter(|(_, w)| w.get("pages_build_output_dir").is_none())
            .map(|(_, w)| wrangler_name(w))
            .collect();
        for zone in zones::zones() {
            for host in &zone.hosts {
                if let zones::Target::Worker(name) | zones::Target::WorkerRoute(name) = host.target
                {
                    let service = zones::worker_service(name);
                    assert!(
                        workers.contains(&service),
                        "no wrangler.toml deploys {service}"
                    );
                }
            }
        }
        Ok(())
    }

    /// The sign-in domain's record is DNS-only, as Auth0's managed
    /// certificates need, and every other `CNAME` stays proxied (a `TXT` record never is).
    #[test]
    fn only_the_sign_in_record_is_dns_only() -> anyhow::Result<()> {
        let cloudflare = cloudflare::synth(&web_apps(), &access_apps())?;
        let records = cloudflare.json["resource"]["cloudflare_dns_record"]
            .as_object()
            .cloned()
            .unwrap_or_default();
        for (id, record) in records.iter().filter(|(_, r)| r["type"] == "CNAME") {
            let dns_only = record["name"] == auth0_branding::SIGN_IN_DOMAIN;
            assert_eq!(record["proxied"], !dns_only, "{id}");
            if dns_only {
                assert_eq!(record["content"], zones::SIGN_IN_ORIGIN);
                assert_eq!(record["type"], "CNAME");
            }
        }
        assert!(records.contains_key("jimhillr_com_account"));
        Ok(())
    }

    /// A Worker that Access guards on `workers.dev` is guarded on its
    /// `jimhillr.com` host too, and its custom domain waits for Access, so
    /// the new host never serves what Access hides on the old one.
    #[test]
    fn access_guards_every_host_of_its_worker() -> anyhow::Result<()> {
        let cloudflare = cloudflare::synth(&web_apps(), &access_apps())?;
        let domains = &cloudflare.json["resource"]["cloudflare_workers_custom_domain"];
        for access in access_apps() {
            let service = access.domain.split('.').next().unwrap_or_default();
            for zone in zones::zones() {
                for host in &zone.hosts {
                    let zones::Target::Worker(name) = host.target else {
                        continue;
                    };
                    if zones::worker_service(name) != service {
                        continue;
                    }
                    let fqdn = zone.fqdn(host.label);
                    assert!(
                        access.also_at.contains(&fqdn),
                        "{} must also guard {fqdn}",
                        access.name
                    );
                    let id = format!("{}_{}", zone.tf_name(), host.label.replace(['-', '.'], "_"));
                    let waits_for = domains[&id]["depends_on"]
                        .as_array()
                        .cloned()
                        .unwrap_or_default();
                    assert!(
                        waits_for.contains(&serde_json::json!(format!(
                            "cloudflare_zero_trust_access_application.{}",
                            access.project
                        ))),
                        "{fqdn} must wait for {}: {waits_for:?}",
                        access.name
                    );
                }
            }
        }
        Ok(())
    }

    /// A web app's Pages project is either an `sv` resource ID (NAM-202)
    /// or, for one made before that rule, `jimhillr-{project}` (NAM-207),
    /// and every Pages host serves a web app listed here.
    #[test]
    fn pages_projects_are_resource_ids_or_old_names() {
        for app in web_apps() {
            assert!(
                crate::constructs::is_resource_id(&app.pages_project, "sv")
                    || app.pages_project == legacy_pages_project(&app.project),
                "{} is neither a resource ID nor jimhillr-{}",
                app.pages_project,
                app.project
            );
        }
        for zone in zones::zones() {
            for host in &zone.hosts {
                if let zones::Target::Pages(project) = host.target {
                    assert!(
                        web_apps().iter().any(|a| a.project == project),
                        "{project} has a Pages host but no web app"
                    );
                }
            }
        }
    }

    #[test]
    fn web_apps_match_the_pages_projects_in_the_repo() -> anyhow::Result<()> {
        let mut ours: Vec<(String, String)> = web_apps()
            .into_iter()
            .map(|a| (a.pages_project.clone(), a.production_host()))
            .collect();
        ours.sort();
        assert_eq!(ours, pages_projects_in_repo()?);
        Ok(())
    }

    /// A site at its own host is served there: the host is a Pages host of
    /// a zone, serving the same Pages project.
    #[test]
    fn each_custom_host_is_a_pages_host_for_its_app() {
        for app in web_apps() {
            let Some(custom) = app.custom_host.as_deref() else {
                continue;
            };
            let served = zones::zones().iter().any(|zone| {
                zone.hosts.iter().any(|host| {
                    zone.fqdn(host.label) == custom
                        && matches!(host.target, zones::Target::Pages(p)
                            if pages_project(p) == app.pages_project)
                })
            });
            assert!(
                served,
                "{custom} is not a Pages host serving {}",
                app.pages_project
            );
        }
    }

    /// Blue Eel is analytics-free (sparkhill/docs/requirements.md, SPRK-006):
    /// no Web Analytics site names its host. Its Pages project is retired, so
    /// it is no web app here and has no Pages custom domain, only its Worker's
    /// route.
    #[test]
    fn blue_eel_has_no_web_analytics_and_no_pages_project() -> anyhow::Result<()> {
        assert!(web_apps().iter().all(|a| a.project != "blue_eel"));
        let cloudflare = cloudflare::synth(&web_apps(), &access_apps())?;
        let resources = &cloudflare.json["resource"];
        assert!(
            resources["cloudflare_web_analytics_site"]
                .get("blue_eel")
                .is_none()
        );
        assert!(
            resources["cloudflare_pages_domain"]
                .get("jimhillr_com_blue_eel")
                .is_none()
        );
        let route = &resources["cloudflare_workers_route"]["jimhillr_com_blue_eel"];
        assert_eq!(route["pattern"], "blue-eel.jimhillr.com/*");
        assert_eq!(route["script"], "jimhillr-blue-eel-api");
        let record = &resources["cloudflare_dns_record"]["jimhillr_com_blue_eel"];
        assert_eq!(record["proxied"], true, "a route needs a proxied record");
        Ok(())
    }

    /// INFR-006 over every application in the stack: no wildcard, which a
    /// preview of an unreviewed branch would match, and nothing but https,
    /// so no program listening on someone's own computer, but Blue Eel's
    /// installed app, at its own addresses.
    #[test]
    fn every_sign_in_returns_only_to_named_https_sites() -> anyhow::Result<()> {
        let auth0 = auth0::synth(&web_apps(), &management_apis(), &edge_sign_ins())?;
        let clients = auth0.json["resource"]["auth0_client"]
            .as_object()
            .ok_or_else(|| anyhow::anyhow!("no applications"))?;
        for (name, client) in clients {
            for field in ["callbacks", "web_origins", "allowed_logout_urls"] {
                // A site that signs in at the edge has no web origins.
                for url in client[field].as_array().into_iter().flatten() {
                    let url = url.as_str().unwrap_or_default();
                    if name == "blue_eel_product" && field != "web_origins" && on_the_device(url) {
                        continue;
                    }
                    assert!(
                        url.starts_with("https://") && !url.contains('*'),
                        "{name} {field}: {url}"
                    );
                }
            }
            assert!(
                client["callbacks"]
                    .as_array()
                    .is_some_and(|c| !c.is_empty()),
                "{name} has no callback"
            );
        }
        for old in ["cookbook", "cahokia", "blue_eel_product"] {
            assert!(clients.contains_key(old), "{old} is not checked");
        }
        Ok(())
    }

    /// One of the addresses Blue Eel's installed app is reached at during a
    /// sign-in.
    fn on_the_device(url: &str) -> bool {
        let app = crate::constructs::NativeApp {
            scheme: BLUE_EEL_APP.to_string(),
        };
        let mut itself = app.callbacks();
        itself.extend(app.logout_urls());
        itself.iter().any(|address| address == url)
    }

    /// Only the app opens at the address Auth0 returns a tablet to.
    #[test]
    fn a_tablet_opens_blue_eel_at_the_address_auth0_returns_to() -> anyhow::Result<()> {
        let blue_eel =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../sparkhill/blue_eel");
        for (file, says) in [
            ("Dioxus.toml", format!("identifier = \"{BLUE_EEL_APP}\"")),
            (
                "android/AndroidManifest.xml",
                format!("android:scheme=\"{BLUE_EEL_APP}\""),
            ),
            (
                "src/native/app_link.rs",
                format!("\"{BLUE_EEL_APP}://callback\""),
            ),
            (
                "src/native/app_link.rs",
                format!("\"{BLUE_EEL_APP}://signed-in\""),
            ),
        ] {
            let text = std::fs::read_to_string(blue_eel.join(file))?;
            assert!(text.contains(&says), "{file}: {says}");
        }
        Ok(())
    }

    /// Auth0's free plan stops at 10 applications (`auth0_applications` in
    /// standards/radar/limits.toml), and only the apply finds out: Blue
    /// Eel's installed app was refused on 2026-12-30.
    #[test]
    fn the_auth0_applications_fit_the_free_plan() -> anyhow::Result<()> {
        let auth0 = auth0::synth(&web_apps(), &management_apis(), &edge_sign_ins())?;
        let here = auth0.json["resource"]["auth0_client"]
            .as_object()
            .map_or(0, serde_json::Map::len);
        // Infra Mint makes these, with the one made by hand that it uses
        // (`AUTH0_INFRA_CREDENTIALS_CLIENT_ID`).
        let minted = include_str!("../../docs/secrets.toml")
            .lines()
            .filter(|line| *line == "mint = \"auth0-app\"")
            .count();
        let all = here + minted + 1;
        assert!(
            all <= 10,
            "{all} Auth0 applications: share one or retire one"
        );
        Ok(())
    }

    /// The jimhillr site's Worker takes www.jimhillr.com with a route that
    /// waits for the /preview Access application, whose domain is the one
    /// the Worker's deploy looks the AUD up by.
    #[test]
    fn www_route_waits_for_its_preview_sign_in() -> anyhow::Result<()> {
        let cloudflare = cloudflare::synth(&web_apps(), &access_apps())?;
        let route = &cloudflare.json["resource"]["cloudflare_workers_route"]["jimhillr_com_www"];
        assert_eq!(route["pattern"], "www.jimhillr.com/*");
        assert_eq!(route["script"], "jimhillr-www");
        assert!(
            cloudflare.json["resource"]["cloudflare_pages_domain"]
                .get("jimhillr_com_www")
                .is_none(),
            "its old Pages project is retired"
        );
        assert_eq!(
            route["depends_on"],
            serde_json::json!(["cloudflare_zero_trust_access_application.www_preview"])
        );
        let app =
            &cloudflare.json["resource"]["cloudflare_zero_trust_access_application"]["www_preview"];
        let mise = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../jimhillr/www_worker/mise.toml"),
        )?;
        let access_domain = mise
            .lines()
            .find_map(|l| l.trim().strip_prefix("ACCESS_DOMAIN = \""))
            .and_then(|l| l.strip_suffix('"'))
            .unwrap_or_default();
        assert_eq!(app["domain"], access_domain);
        assert_eq!(access_domain, "www.jimhillr.com/preview");
        Ok(())
    }

    #[test]
    fn pane_access_app_matches_pane_deploy_url() -> anyhow::Result<()> {
        let mise = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../pane/cloudflare/mise.toml"),
        )?;
        let deploy_host = mise
            .lines()
            .find_map(|l| l.trim().strip_prefix("DEPLOY_URL = \"https://"))
            .and_then(|l| l.strip_suffix('"'))
            .unwrap_or_default();
        let pane = access_apps()
            .into_iter()
            .find(|a| a.project == "pane")
            .ok_or_else(|| anyhow::anyhow!("pane access app missing"))?;
        assert_eq!(pane.domain, deploy_host);
        assert_eq!(pane.bypass_paths, vec!["/version.json", "/api/reports"]);
        Ok(())
    }
}
