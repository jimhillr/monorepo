//! The public surfaces inventory (Jim, 2026-12-09: "inventory every public
//! domain and its API surface and audit that those surfaces are within the
//! safety of our risk and privacy standards"). Every host the infrastructure code makes
//! public (each `wrangler.toml`, the `infra` stacks), beside the threat
//! model surface and endpoints that claim it, the domain names held, and,
//! given an export of the account, what is really live.
//!
//! The inventory is generated, never committed: the `wrangler.toml` files,
//! `infra/out/*/main.tf.json`, each `docs/threat.toml` and
//! `infra/docs/domains/` are its sources. THR-012 and THR-013 hold the infrastructure code
//! to deny by default; the live comparison holds the account to the infrastructure code.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{Code, Finding, Surface, ThreatFile};

/// What one `wrangler.toml` deploys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deployable {
    /// The top-level project directory.
    pub project: String,
    /// The repo-relative `wrangler.toml`.
    pub config: String,
    /// The Worker or Pages project name.
    pub name: String,
    /// A Pages project (`pages_build_output_dir`) rather than a Worker.
    pub pages: bool,
    /// A Worker that serves static assets (an `[assets]` table).
    pub assets: bool,
    pub workers_dev: Option<bool>,
    pub preview_urls: Option<bool>,
    /// Route patterns and custom domains.
    pub routes: Vec<String>,
}

impl Deployable {
    /// Whether its deploy uploads a folder of static files, so it serves
    /// `security.txt` (THR-014): a Pages project or a Worker with assets.
    #[must_use]
    pub fn serves_files(&self) -> bool {
        self.pages || self.assets
    }

    /// Whether the Worker answers on `workers.dev`: Wrangler's default is on
    /// unless the Worker has routes.
    #[must_use]
    pub fn on_workers_dev(&self) -> bool {
        !self.pages && self.workers_dev.unwrap_or(self.routes.is_empty())
    }

    /// Whether each uploaded version gets a public preview URL: Wrangler's
    /// default follows `workers_dev`.
    #[must_use]
    pub fn previews_on(&self) -> bool {
        !self.pages && self.preview_urls.unwrap_or_else(|| self.on_workers_dev())
    }
}

#[derive(Deserialize)]
struct WranglerFile {
    name: Option<String>,
    main: Option<String>,
    pages_build_output_dir: Option<String>,
    workers_dev: Option<bool>,
    preview_urls: Option<bool>,
    assets: Option<toml::Table>,
    route: Option<RouteSpec>,
    #[serde(default)]
    routes: Vec<RouteSpec>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RouteSpec {
    Pattern(String),
    Table { pattern: String },
}

impl RouteSpec {
    fn pattern(self) -> String {
        match self {
            RouteSpec::Pattern(p) | RouteSpec::Table { pattern: p } => p,
        }
    }
}

/// Reads a `wrangler.toml`. `None` when it deploys nothing (no `main` and
/// no `pages_build_output_dir`).
///
/// # Errors
///
/// When the file isn't valid TOML or has no `name`.
pub fn parse_wrangler(
    project: &str,
    config: &str,
    text: &str,
) -> Result<Option<Deployable>, String> {
    let file: WranglerFile =
        toml::from_str(text).map_err(|e| format!("{config}: {}", e.message().trim()))?;
    let pages = file.pages_build_output_dir.is_some();
    if !pages && file.main.is_none() {
        return Ok(None);
    }
    let name = file.name.ok_or_else(|| format!("{config}: no `name`"))?;
    let routes = file
        .route
        .into_iter()
        .chain(file.routes)
        .map(RouteSpec::pattern)
        .collect();
    Ok(Some(Deployable {
        project: project.to_string(),
        config: config.to_string(),
        name,
        pages,
        assets: file.assets.is_some(),
        workers_dev: file.workers_dev,
        preview_urls: file.preview_urls,
        routes,
    }))
}

/// A host an `infra` stack makes public (a DNS record, a Worker route or
/// custom domain, a Pages domain) or puts behind Access.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IacHost {
    pub host: String,
    /// The `OpenTofu` resource type, such as `cloudflare_dns_record`.
    pub resource: String,
    /// The repo-relative `main.tf.json`.
    pub source: String,
}

impl IacHost {
    /// An Access application, not a host of its own.
    #[must_use]
    pub fn is_access(&self) -> bool {
        self.resource == "cloudflare_zero_trust_access_application"
    }
}

/// A domain name held, from `infra/docs/domains/<name>.md`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Domain {
    pub name: String,
    pub file: String,
    /// What it serves, from the file's `**Serves:**` line.
    pub serves: String,
}

/// What is live on the account. The job engine reads it
/// (`operate/job_engine/src/public_surfaces.rs`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct LiveAccount {
    /// The account's `workers.dev` subdomain.
    #[serde(default)]
    pub subdomain: Option<String>,
    #[serde(default)]
    pub workers: Vec<LiveWorker>,
    #[serde(default)]
    pub pages: Vec<LivePages>,
    /// `None` when the token can't read Access applications.
    #[serde(default)]
    pub access: Option<Vec<LiveAccessApp>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LiveWorker {
    pub name: String,
    pub workers_dev: bool,
    pub previews: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LivePages {
    pub name: String,
    #[serde(default)]
    pub domains: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LiveAccessApp {
    pub name: String,
    pub domain: String,
}

/// Everything the inventory reads.
pub struct Sources<'a> {
    pub deployables: &'a [Deployable],
    /// Each project's parsed threat model.
    pub models: &'a [(String, ThreatFile)],
    pub iac_hosts: &'a [IacHost],
    pub domains: &'a [Domain],
    pub live: Option<&'a LiveAccount>,
    /// Names `standards/resources.toml` keeps by hand or retires: live but
    /// not in a `wrangler.toml` on purpose, so only a warning.
    pub by_hand: &'a [String],
}

/// One public host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Host {
    pub host: String,
    /// `worker`, `worker previews`, `pages`, `pages previews`, `route` or
    /// the `infra` resource type.
    pub kind: String,
    pub project: String,
    /// The infrastructure code file that makes it public.
    pub source: String,
    /// The `project/surface` that claims it.
    pub surface: Option<String>,
    pub access: Option<String>,
    pub data: Option<String>,
    /// `on`, `off` or `missing` from the live export; `None` without one.
    pub live: Option<String>,
}

/// One endpoint of a surface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EndpointRow {
    pub project: String,
    pub surface: String,
    pub host: String,
    pub methods: String,
    pub path: String,
    pub access: String,
    pub data: String,
    pub notes: String,
}

/// The inventory and what it found.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Inventory {
    pub hosts: Vec<Host>,
    pub endpoints: Vec<EndpointRow>,
    pub domains: Vec<Domain>,
    /// THR-012 and THR-013.
    #[serde(skip)]
    pub findings: Vec<Finding>,
    /// Where the account differs from the infrastructure code; each one fails the run.
    pub live_findings: Vec<String>,
    /// Whether a live export was compared.
    pub live_checked: bool,
}

/// The host of a URL, lowercased: `https://a.b/c` is `a.b`.
#[must_use]
pub fn url_host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    rest.split(['/', '?', '#']).next().unwrap_or(rest)
}

/// The account's `workers.dev` subdomain, from the live export or else
/// from any surface URL on `<worker>.<subdomain>.workers.dev`.
fn subdomain(sources: &Sources) -> String {
    if let Some(sub) = sources.live.and_then(|l| l.subdomain.clone()) {
        return sub;
    }
    sources
        .models
        .iter()
        .flat_map(|(_, f)| &f.surface)
        .filter_map(|s| s.url.as_deref())
        .map(url_host)
        .find_map(|h| {
            let mut parts = h.strip_suffix(".workers.dev")?.rsplit('.');
            parts.next().map(str::to_string)
        })
        .unwrap_or_else(|| "<account>".to_string())
}

/// The surface whose `url` is on `host`, in any project.
fn claim<'a>(sources: &'a Sources, host: &str) -> Option<(&'a str, &'a Surface)> {
    sources.models.iter().find_map(|(project, file)| {
        file.surface
            .iter()
            .find(|s| s.url.as_deref().map(url_host) == Some(host))
            .map(|s| (project.as_str(), s))
    })
}

fn host_row(sources: &Sources, host: String, kind: &str, project: &str, source: &str) -> Host {
    let claimed = claim(sources, &host);
    Host {
        kind: kind.to_string(),
        project: project.to_string(),
        source: source.to_string(),
        surface: claimed.map(|(p, s)| format!("{p}/{}", s.name)),
        access: claimed.map(|(_, s)| s.access.as_str().to_string()),
        data: claimed.map(|(_, s)| s.data.as_str().to_string()),
        live: None,
        host,
    }
}

/// Builds the inventory and runs THR-012 and THR-013 and, with a live
/// export, the live comparison.
#[must_use]
pub fn inventory(sources: &Sources) -> Inventory {
    let sub = subdomain(sources);
    let mut inv = Inventory {
        domains: sources.domains.to_vec(),
        live_checked: sources.live.is_some(),
        ..Inventory::default()
    };
    for d in sources.deployables {
        add_deployable(sources, &sub, d, &mut inv);
    }
    for h in sources.iac_hosts.iter().filter(|h| !h.is_access()) {
        let project = "infra";
        let row = host_row(sources, h.host.clone(), &h.resource, project, &h.source);
        unclaimed(&row, &mut inv.findings);
        inv.hosts.push(row);
    }
    for (project, file) in sources.models {
        for s in &file.surface {
            // A surface with no url of its own (one the live check mustn't
            // GET, such as a POST-only form) is on its file's first host.
            let host = s
                .url
                .as_deref()
                .or_else(|| file.surface.iter().find_map(|o| o.url.as_deref()))
                .map_or("(no url)", url_host);
            for e in &s.endpoint {
                inv.endpoints.push(EndpointRow {
                    project: project.clone(),
                    surface: s.name.clone(),
                    host: host.to_string(),
                    methods: if e.methods.is_empty() {
                        "any".into()
                    } else {
                        e.methods.join(", ")
                    },
                    path: e.path.clone(),
                    access: e.access_in(s).as_str().into(),
                    data: e.data_in(s).as_str().into(),
                    notes: e.notes.clone().unwrap_or_default(),
                });
            }
        }
    }
    if let Some(live) = sources.live {
        compare_live(sources, live, &mut inv);
    }
    inv
}

fn add_deployable(sources: &Sources, sub: &str, d: &Deployable, inv: &mut Inventory) {
    if d.pages {
        let host = format!("{}.pages.dev", d.name);
        let mut row = host_row(sources, host.clone(), "pages", &d.project, &d.config);
        unclaimed(&row, &mut inv.findings);
        let previews = claim(sources, &host)
            .and_then(|(_, s)| s.previews)
            .map(|a| a.as_str().to_string());
        let mut preview = host_row(
            sources,
            format!("*.{host}"),
            "pages previews",
            &d.project,
            &d.config,
        );
        preview.surface.clone_from(&row.surface);
        preview.access = previews;
        preview.data.clone_from(&row.data);
        row.kind = "pages".into();
        inv.hosts.push(row);
        inv.hosts.push(preview);
        return;
    }
    if d.workers_dev.is_none() || d.preview_urls != Some(false) {
        let mut missing = Vec::new();
        if d.workers_dev.is_none() {
            missing.push("`workers_dev`");
        }
        if d.preview_urls.is_none() {
            missing.push("`preview_urls = false`");
        }
        let message = if missing.is_empty() {
            format!(
                "Worker `{}` sets `preview_urls = true`: every uploaded version stays callable on its own public URL; set it to false",
                d.name
            )
        } else {
            format!(
                "Worker `{}` doesn't set {}, so Cloudflare's open defaults apply ({}); deny by default: set both explicitly",
                d.name,
                missing.join(" or "),
                if d.previews_on() {
                    "workers.dev and preview URLs on"
                } else {
                    "workers.dev on"
                }
            )
        };
        inv.findings.push(Finding {
            code: Code::Thr013,
            path: d.config.clone(),
            message,
        });
    }
    let main = host_row(
        sources,
        format!("{}.{sub}.workers.dev", d.name),
        "worker",
        &d.project,
        &d.config,
    );
    let previews = d.previews_on().then(|| {
        let mut row = host_row(
            sources,
            format!("*-{}.{sub}.workers.dev", d.name),
            "worker previews",
            &d.project,
            &d.config,
        );
        row.surface.clone_from(&main.surface);
        row.data.clone_from(&main.data);
        // Each old version, with today's secrets and bindings.
        row.access = Some("public".into());
        row
    });
    if d.on_workers_dev() {
        unclaimed(&main, &mut inv.findings);
        inv.hosts.push(main);
    }
    inv.hosts.extend(previews);
    for route in &d.routes {
        let host = url_host(route.trim_end_matches('*')).to_string();
        let row = host_row(sources, host, "route", &d.project, &d.config);
        unclaimed(&row, &mut inv.findings);
        inv.hosts.push(row);
    }
}

/// THR-012: a public host no surface claims.
fn unclaimed(row: &Host, findings: &mut Vec<Finding>) {
    if row.surface.is_some() {
        return;
    }
    findings.push(Finding {
        code: Code::Thr012,
        path: row.source.clone(),
        message: format!(
            "{} host {} is public, but no [[surface]] in any docs/threat.toml has a url on it; claim it in {}/docs/threat.toml with its endpoints",
            row.kind, row.host, row.project
        ),
    });
}

fn compare_live(sources: &Sources, live: &LiveAccount, inv: &mut Inventory) {
    let workers: Vec<&Deployable> = sources.deployables.iter().filter(|d| !d.pages).collect();
    let pages: Vec<&Deployable> = sources.deployables.iter().filter(|d| d.pages).collect();
    for row in &mut inv.hosts {
        row.live = Some(live_state(row, live).into());
    }
    for w in &live.workers {
        let Some(d) = workers.iter().find(|d| d.name == w.name) else {
            if sources.by_hand.contains(&w.name) {
                inv.live_findings.push(format!(
                    "warning: Worker `{}` is deployed with no wrangler.toml; standards/resources.toml keeps or retires it",
                    w.name
                ));
                continue;
            }
            inv.live_findings.push(format!(
                "Worker `{}` is deployed, but no wrangler.toml defines it",
                w.name
            ));
            continue;
        };
        if w.workers_dev && !d.on_workers_dev() {
            inv.live_findings.push(format!(
                "Worker `{}` answers on workers.dev, but {} turns it off",
                w.name, d.config
            ));
        }
        if w.previews && d.preview_urls != Some(true) {
            inv.live_findings.push(format!(
                "Worker `{}` has public preview URLs on; {} should set `preview_urls = false` and the next deploy turns them off",
                w.name, d.config
            ));
        }
    }
    for p in &live.pages {
        let Some(d) = pages.iter().find(|d| d.name == p.name) else {
            if sources.by_hand.contains(&p.name) {
                inv.live_findings.push(format!(
                    "warning: Pages project `{}` is deployed with no wrangler.toml; standards/resources.toml keeps or retires it",
                    p.name
                ));
                continue;
            }
            inv.live_findings.push(format!(
                "Pages project `{}` is deployed, but no wrangler.toml defines it",
                p.name
            ));
            continue;
        };
        let own = format!("{}.pages.dev", d.name);
        for domain in p.domains.iter().filter(|h| **h != own) {
            if !inv.hosts.iter().any(|h| h.host == *domain) {
                inv.live_findings.push(format!(
                    "Pages project `{}` serves custom domain {domain}, which no IaC defines",
                    p.name
                ));
            }
        }
    }
    let Some(apps) = &live.access else {
        inv.live_findings
            .push("warning: the token can't read Access applications; not compared".into());
        return;
    };
    let iac: BTreeSet<&str> = sources
        .iac_hosts
        .iter()
        .filter(|h| h.is_access())
        .map(|h| h.host.as_str())
        .collect();
    for app in apps {
        if !iac.contains(app.domain.as_str()) {
            inv.live_findings.push(format!(
                "Access application `{}` ({}) was made by hand; no infra stack defines it (security rule 8)",
                app.name, app.domain
            ));
        }
    }
}

fn live_state(row: &Host, live: &LiveAccount) -> &'static str {
    let worker = |name: &str| live.workers.iter().find(|w| w.name == name);
    let name_of = || {
        row.host
            .trim_start_matches("*-")
            .trim_start_matches("*.")
            .split('.')
            .next()
            .unwrap_or_default()
            .to_string()
    };
    let on = |b: bool| if b { "on" } else { "off" };
    match row.kind.as_str() {
        "worker" => worker(&name_of()).map_or("missing", |w| on(w.workers_dev)),
        "worker previews" => worker(&name_of()).map_or("missing", |w| on(w.previews)),
        "pages" | "pages previews" => {
            let name = name_of();
            if live.pages.iter().any(|p| p.name == name) {
                "on"
            } else {
                "missing"
            }
        }
        _ => {
            let custom = live.pages.iter().any(|p| p.domains.contains(&row.host));
            if custom { "on" } else { "unchecked" }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse_threat_file;

    fn worker(name: &str, workers_dev: Option<bool>, preview_urls: Option<bool>) -> Deployable {
        Deployable {
            project: "p".into(),
            config: "p/wrangler.toml".into(),
            name: name.into(),
            pages: false,
            assets: false,
            workers_dev,
            preview_urls,
            routes: Vec::new(),
        }
    }

    fn model(text: &str) -> Vec<(String, ThreatFile)> {
        let file = parse_threat_file(text).unwrap_or_else(|e| panic!("{e}"));
        vec![("p".into(), file)]
    }

    const MODEL: &str = r#"
reviewed = "2026-12-09"
summary = "s"
[[surface]]
name = "api"
kind = "worker"
url = "https://w.acct.workers.dev/health"
access = "token"
data = "private"
[[surface.endpoint]]
path = "/health"
methods = ["GET"]
access = "public"
data = "public"
[[surface.endpoint]]
path = "/v1/state"
"#;

    #[test]
    fn parses_workers_pages_and_skips_others() {
        let w = parse_wrangler(
            "p",
            "p/wrangler.toml",
            "name = \"w\"\nmain = \"x.mjs\"\npreview_urls = false\nroutes = [{ pattern = \"a.example.com/*\", custom_domain = true }]\n",
        );
        let w = w
            .unwrap_or_else(|e| panic!("{e}"))
            .unwrap_or_else(|| panic!("none"));
        assert_eq!(w.routes, vec!["a.example.com/*"]);
        assert!(!w.on_workers_dev());
        let pages = parse_wrangler(
            "p",
            "c",
            "name = \"s\"\npages_build_output_dir = \"dist\"\n",
        );
        assert!(pages.is_ok_and(|d| d.is_some_and(|d| d.pages)));
        assert!(parse_wrangler("p", "c", "name = \"lib\"\n").is_ok_and(|d| d.is_none()));
    }

    #[test]
    fn open_defaults_are_thr013_and_claimed_hosts_pass() {
        let deployables = [worker("w", None, None)];
        let models = model(MODEL);
        let inv = inventory(&Sources {
            deployables: &deployables,
            models: &models,
            iac_hosts: &[],
            domains: &[],
            live: None,
            by_hand: &[],
        });
        let codes: Vec<Code> = inv.findings.iter().map(|f| f.code).collect();
        assert_eq!(codes, vec![Code::Thr013]);
        assert_eq!(inv.hosts[0].host, "w.acct.workers.dev");
        assert_eq!(inv.hosts[0].surface.as_deref(), Some("p/api"));
        assert_eq!(inv.hosts[1].kind, "worker previews");
        assert_eq!(inv.endpoints.len(), 2);
        assert_eq!(inv.endpoints[1].access, "token");
        assert_eq!(inv.endpoints[1].methods, "any");
    }

    #[test]
    fn unclaimed_worker_is_thr012() {
        let deployables = [worker("other", Some(true), Some(false))];
        let models = model(MODEL);
        let inv = inventory(&Sources {
            deployables: &deployables,
            models: &models,
            iac_hosts: &[],
            domains: &[],
            live: None,
            by_hand: &[],
        });
        let codes: Vec<Code> = inv.findings.iter().map(|f| f.code).collect();
        assert_eq!(codes, vec![Code::Thr012]);
    }

    #[test]
    fn live_drift_is_reported() {
        let deployables = [worker("w", Some(true), Some(false))];
        let models = model(MODEL);
        let live = LiveAccount {
            subdomain: Some("acct".into()),
            workers: vec![
                LiveWorker {
                    name: "w".into(),
                    workers_dev: true,
                    previews: true,
                },
                LiveWorker {
                    name: "stray".into(),
                    workers_dev: true,
                    previews: false,
                },
            ],
            pages: Vec::new(),
            access: Some(vec![LiveAccessApp {
                name: "hand".into(),
                domain: "w.acct.workers.dev/admin".into(),
            }]),
        };
        let inv = inventory(&Sources {
            deployables: &deployables,
            models: &models,
            iac_hosts: &[],
            domains: &[],
            live: Some(&live),
            by_hand: &[],
        });
        assert_eq!(inv.hosts[0].live.as_deref(), Some("on"));
        let text = inv.live_findings.join("\n");
        assert!(text.contains("preview URLs on"), "{text}");
        assert!(text.contains("`stray`"), "{text}");
        assert!(text.contains("made by hand"), "{text}");
    }

    #[test]
    fn url_host_strips_scheme_and_path() {
        assert_eq!(url_host("https://a.b.dev/x?y"), "a.b.dev");
        assert_eq!(url_host("a.b.dev/*"), "a.b.dev");
    }
}
