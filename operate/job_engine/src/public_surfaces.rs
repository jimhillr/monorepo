//! The public surfaces inventory and audit: every host the code makes public,
//! what claims it, the live Cloudflare account against both, and what each
//! declared address answers against its threat model. The rules (THR-012 to
//! THR-014 and the live comparisons) are `risk_model`'s; "Public surfaces" and
//! "Live check" in `standards/docs/security.md` explain them.
//!
//! `build.rs` builds the files the inventory reads into the Worker, so they
//! are `main`'s as of its last deploy. A change to one of them redeploys it
//! (`# affected-by:` in `mise.toml`).

use std::collections::BTreeMap;

use risk_model::{
    Account, Date, Domain, EndpointRow, Host, Inventory, LiveAccessApp, LiveAccount, LiveCheck,
    LivePages, LiveWorker, PagesProject, Probe, inventory_of,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

/// `FILES`: each file's repo-relative path and text.
mod built_in {
    include!(concat!(env!("OUT_DIR"), "/surface_files.rs"));
}

/// How long after a report the next one is due: a week, less an hour so a
/// report made a moment later than its cron still counts as a week old.
const DUE_AFTER_MS: u64 = (7 * 24 - 1) * 60 * 60 * 1000;

/// What marks a live finding that is not a problem: something
/// `standards/resources.toml` keeps or retires by hand.
const WARNING: &str = "warning: ";

/// The report's format. A report in an older one is due again at once.
const VERSION: u32 = 3;

/// The most of a `security.txt` that is kept.
const BODY_CHARS: usize = 4096;

/// What the job read of the account, what each address answered, and each
/// read that failed.
#[derive(Debug, Default)]
pub struct Reads {
    pub live: LiveAccount,
    /// The newest preview address of each Pages project that has one.
    pub previews: BTreeMap<String, String>,
    pub probes: Vec<Probe>,
    pub errors: Vec<String>,
}

impl Reads {
    /// The value of a read, or `None` with `what` and why kept as an error.
    pub fn keep<T>(&mut self, what: &str, read: Result<T, String>) -> Option<T> {
        read.map_err(|e| self.errors.push(format!("{what}: {e}")))
            .ok()
    }

    /// The account read so far against the threat models of the files built
    /// into this Worker.
    #[must_use]
    pub fn live_check(&self) -> LiveCheck {
        self.check_of(&built_in_files())
    }

    fn check_of(&self, files: &BTreeMap<String, String>) -> LiveCheck {
        let project = |p: &LivePages| PagesProject {
            name: p.name.clone(),
            domains: p.domains.clone(),
            preview_url: self.previews.get(&p.name).cloned(),
        };
        let account = Account {
            pages: self.live.pages.iter().map(project).collect(),
            workers: self.live.workers.iter().map(|w| w.name.clone()).collect(),
        };
        LiveCheck::new(files, account)
    }
}

/// The files built into this Worker, by repo-relative path.
fn built_in_files() -> BTreeMap<String, String> {
    built_in::FILES
        .iter()
        .map(|(path, text)| ((*path).to_owned(), (*text).to_owned()))
        .collect()
}

/// `reports/public-surfaces.json`, version [`VERSION`].
#[derive(Debug, Serialize)]
pub struct PublicSurfacesReport {
    pub version: u32,
    pub taken_at: String,
    /// Which files it was made from ([`files_id`]).
    pub files: String,
    /// What breaks a rule or differs from the code.
    pub findings: Vec<String>,
    /// What a live address or deployment does that its threat model doesn't
    /// say.
    pub mismatches: Vec<String>,
    /// How many addresses were asked.
    pub asked: usize,
    /// Live, but kept or retired by hand on purpose.
    pub warnings: Vec<String>,
    /// What the job couldn't read, so didn't check.
    pub errors: Vec<String>,
    pub hosts: Vec<Host>,
    pub endpoints: Vec<EndpointRow>,
    pub domains: Vec<Domain>,
}

impl PublicSurfacesReport {
    /// The report on the files built into this Worker.
    #[must_use]
    pub fn new(taken_at: String, reads: Reads) -> Self {
        Self::of(&built_in_files(), taken_at, reads)
    }

    fn of(files: &BTreeMap<String, String>, taken_at: String, reads: Reads) -> Self {
        let (inventory, left_out) = inventory_of(files, Some(&reads.live));
        let Inventory {
            hosts,
            endpoints,
            domains,
            findings: broken,
            live_findings,
            ..
        } = inventory;
        let mut findings: Vec<String> = broken
            .iter()
            .map(|f| format!("{} {}: {}", f.code.as_str(), f.path, f.message))
            .collect();
        let mut warnings = Vec::new();
        for found in live_findings {
            match found.strip_prefix(WARNING) {
                Some(kept) => warnings.push(kept.to_owned()),
                None => findings.push(found),
            }
        }
        let check = reads.check_of(files);
        let mut errors = reads.errors;
        errors.extend(left_out);
        let mismatches = match taken_at.get(..10).unwrap_or_default().parse::<Date>() {
            Ok(today) => check.findings(&reads.probes, today),
            Err(why) => {
                errors.push(format!("today's date: {why}"));
                Vec::new()
            }
        };
        Self {
            version: VERSION,
            taken_at,
            files: files_id(),
            findings,
            mismatches,
            asked: reads.probes.len(),
            warnings,
            errors,
            hosts,
            endpoints,
            domains,
        }
    }

    /// The report of a run that could read nothing.
    #[must_use]
    pub fn failed(taken_at: String, error: String) -> Self {
        Self {
            version: VERSION,
            taken_at,
            files: files_id(),
            findings: Vec::new(),
            mismatches: Vec::new(),
            asked: 0,
            warnings: Vec::new(),
            errors: vec![error],
            hosts: Vec::new(),
            endpoints: Vec::new(),
            domains: Vec::new(),
        }
    }

    /// One line for the log.
    #[must_use]
    pub fn summary(&self) -> String {
        format!(
            "public-surfaces: {} host(s), {} finding(s), {} address(es) asked, {} mismatch(es), {} warning(s), {} error(s)",
            self.hosts.len(),
            self.findings.len(),
            self.asked,
            self.mismatches.len(),
            self.warnings.len(),
            self.errors.len()
        )
    }
}

/// The SHA-256 of the files built into this Worker: another one means the
/// code exposes, claims or keeps something else.
#[must_use]
pub fn files_id() -> String {
    let mut hash = Sha256::new();
    for part in built_in::FILES.iter().flat_map(|(path, text)| [path, text]) {
        hash.update(part.len().to_le_bytes());
        hash.update(part.as_bytes());
    }
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Whether the daily cron should run the check: weekly (Jim, 2026-12-09:
/// "We don't need to run the API surface audit everyday. More like once a
/// week."), and sooner when the files have changed since the last report,
/// written at `at_ms`, it couldn't read everything, or an older version of
/// this job wrote it.
#[must_use]
pub fn due(last: Option<(&str, u64)>, now_ms: u64) -> bool {
    #[derive(Deserialize)]
    struct Last {
        version: u32,
        files: String,
        errors: Vec<String>,
    }
    let Some((json, at_ms)) = last else {
        return true;
    };
    now_ms.saturating_sub(at_ms) >= DUE_AFTER_MS
        || serde_json::from_str::<Last>(json).map_or(true, |last| {
            last.version != VERSION || !last.errors.is_empty() || last.files != files_id()
        })
}

/// The `result` of a Cloudflare answer.
fn answer(body: &str) -> Result<Value, String> {
    let mut v: Value = serde_json::from_str(body).map_err(|e| format!("invalid JSON: {e}"))?;
    if v["success"].as_bool() != Some(true) {
        return Err(format!("Cloudflare API error: {}", v["errors"]));
    }
    Ok(v["result"].take())
}

/// The list in a Cloudflare answer.
fn list(body: &str) -> Result<Vec<Value>, String> {
    match answer(body)? {
        Value::Array(items) => Ok(items),
        _ => Err("Cloudflare answered no list".to_owned()),
    }
}

/// Parses `GET /accounts/{id}/workers/subdomain`.
///
/// # Errors
///
/// When the answer isn't a success.
pub fn parse_workers_subdomain(body: &str) -> Result<Option<String>, String> {
    Ok(answer(body)?["subdomain"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned))
}

/// Parses `GET /accounts/{id}/workers/scripts/{name}/subdomain`.
///
/// # Errors
///
/// When the answer isn't a success.
pub fn parse_worker_subdomain(name: &str, body: &str) -> Result<LiveWorker, String> {
    let result = answer(body)?;
    Ok(LiveWorker {
        name: name.to_string(),
        workers_dev: result["enabled"].as_bool().unwrap_or(false),
        previews: result["previews_enabled"].as_bool().unwrap_or(false),
    })
}

/// Parses one page of `GET /accounts/{id}/pages/projects?per_page=10&page=N`.
///
/// # Errors
///
/// When the answer isn't a success or has no list.
pub fn parse_pages_projects_page(body: &str) -> Result<Vec<LivePages>, String> {
    Ok(list(body)?
        .iter()
        .filter_map(|p| {
            let domains = p["domains"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|d| d.as_str().map(ToOwned::to_owned))
                .collect();
            Some(LivePages {
                name: p["name"].as_str()?.to_string(),
                domains,
            })
        })
        .collect())
}

/// Parses `GET /accounts/{id}/pages/projects/{name}/deployments?env=preview&per_page=1`:
/// the newest preview's address, or `None` when there is no preview.
///
/// # Errors
///
/// When the answer isn't a success or has no list.
pub fn parse_newest_preview(body: &str) -> Result<Option<String>, String> {
    Ok(list(body)?
        .first()
        .and_then(|d| d["url"].as_str())
        .map(ToOwned::to_owned))
}

/// One address's answer. `headers` may repeat a name; the values are joined.
/// `body` is what the caller read of a `security.txt`, `None` for any other.
#[must_use]
pub fn probe(
    url: String,
    status: u16,
    headers: impl Iterator<Item = (String, String)>,
    body: Option<&str>,
) -> Probe {
    let mut by_name: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in headers {
        by_name
            .entry(name.to_ascii_lowercase())
            .and_modify(|all| {
                all.push_str(", ");
                all.push_str(&value);
            })
            .or_insert(value);
    }
    Probe {
        url,
        status,
        location: by_name.get("location").cloned(),
        headers: by_name,
        body: body.map(|text| text.chars().take(BODY_CHARS).collect()),
    }
}

/// Parses `GET /accounts/{id}/access/apps`.
///
/// # Errors
///
/// When the answer isn't a success, has no list, or is only part of one: an
/// application left out could be one made by hand.
pub fn parse_access_apps(body: &str) -> Result<Vec<LiveAccessApp>, String> {
    let items = list(body)?;
    let total = serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|v| v["result_info"]["total_count"].as_u64());
    if let Some(total) = total.filter(|total| *total > items.len() as u64) {
        return Err(format!("read only {} of {total}", items.len()));
    }
    Ok(items
        .iter()
        .filter_map(|a| {
            Some(LiveAccessApp {
                name: a["name"].as_str()?.to_string(),
                domain: a["domain"].as_str()?.to_string(),
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: &str = "2026-12-29T14:20:00Z";

    fn worker(name: &str, previews: bool) -> LiveWorker {
        LiveWorker {
            name: name.into(),
            workers_dev: false,
            previews,
        }
    }

    #[test]
    fn parses_cloudflare_surface_endpoints() {
        assert_eq!(
            parse_workers_subdomain(r#"{"success":true,"result":{"subdomain":"acct"}}"#),
            Ok(Some("acct".to_string()))
        );
        assert_eq!(
            parse_worker_subdomain(
                "jimhillr-pane",
                r#"{"success":true,"result":{"enabled":false,"previews_enabled":true}}"#
            ),
            Ok(worker("jimhillr-pane", true))
        );
        assert_eq!(
            parse_pages_projects_page(
                r#"{"success":true,"result":[{"name":"p","domains":["www.example.com"]}]}"#
            ),
            Ok(vec![LivePages {
                name: "p".to_string(),
                domains: vec!["www.example.com".to_string()],
            }])
        );
        let apps = |total: u32| {
            parse_access_apps(&format!(
                r#"{{"success":true,"result":[{{"name":"pane","domain":"pane.example.com"}}],"result_info":{{"total_count":{total}}}}}"#
            ))
        };
        assert_eq!(apps(1).map(|a| a.len()), Ok(1));
        assert_eq!(apps(26), Err("read only 1 of 26".to_string()));
        for bad in [r#"{"success":false,"errors":["no"]}"#, "<html>", "{}"] {
            assert!(parse_workers_subdomain(bad).is_err());
            assert!(parse_worker_subdomain("w", bad).is_err());
            assert!(parse_pages_projects_page(bad).is_err());
            assert!(parse_access_apps(bad).is_err());
        }
    }

    /// The real files: every kind is built in, and `main` breaks no rule.
    #[test]
    fn the_repos_own_files_are_built_in() {
        let paths: Vec<&str> = built_in::FILES.iter().map(|(path, _)| *path).collect();
        for path in [
            "operate/job_engine/wrangler.toml",
            "operate/docs/threat.toml",
            "infra/out/cloudflare/main.tf.json",
            "standards/resources.toml",
        ] {
            assert!(paths.contains(&path), "{path}");
        }
        for part in ["/docs/risks/surfaces/", "infra/docs/domains/"] {
            assert!(paths.iter().any(|p| p.contains(part)), "{part}");
        }
        let mut reads = Reads::default();
        reads.live.access = Some(Vec::new());
        let report = PublicSurfacesReport::new(AT.into(), reads);
        assert_eq!(report.errors, Vec::<String>::new());
        assert_eq!(report.findings, Vec::<String>::new());
        assert!(report.hosts.len() > 20 && !report.endpoints.is_empty());
        assert_eq!(report.asked, 0);
        let targets = Reads::default().live_check().targets();
        assert!(targets.len() > 20, "{}", targets.len());
    }

    #[test]
    fn runs_weekly_and_sooner_when_the_files_change_or_a_read_failed() {
        let day = 24 * 60 * 60 * 1000;
        let json = |report: &PublicSurfacesReport| serde_json::to_string(report).unwrap();
        let mut report = PublicSurfacesReport::new(AT.into(), Reads::default());
        let good = json(&report);
        assert!(due(None, day));
        assert!(!due(Some((&good, day)), 7 * day));
        assert!(due(Some((&good, day)), 8 * day - 5));
        let older = good.replace("\"version\":3", "\"version\":2");
        assert!(older != good && due(Some((&older, day)), day));
        report.files = "other".into();
        assert!(due(Some((&json(&report), day)), day));
        let failed = PublicSurfacesReport::failed(AT.into(), "HTTP 503".into());
        assert!(due(Some((&json(&failed), day)), day));
        assert!(due(Some(("{}", day)), day));
    }

    #[test]
    fn reads_the_newest_preview_and_an_answer() {
        let one = r#"{"success":true,"result":[{"url":"https://abc.p.pages.dev"}]}"#;
        assert_eq!(
            parse_newest_preview(one),
            Ok(Some("https://abc.p.pages.dev".to_string()))
        );
        assert_eq!(
            parse_newest_preview(r#"{"success":true,"result":[]}"#),
            Ok(None)
        );
        assert!(parse_newest_preview(r#"{"success":false,"errors":["no"]}"#).is_err());

        let headers = [("Location", "https://a"), ("Vary", "a"), ("vary", "b")]
            .map(|(k, v)| (k.to_string(), v.to_string()));
        let long = "é".repeat(5000);
        let got = probe("https://x".into(), 302, headers.into_iter(), Some(&long));
        assert_eq!(got.location.as_deref(), Some("https://a"));
        assert_eq!(got.headers["vary"], "a, b");
        assert_eq!(got.body.map(|b| b.chars().count()), Some(4096));
    }

    /// A site is held to its threat model from the same listing.
    #[test]
    fn reports_a_site_that_does_not_answer_as_its_threat_model_says() {
        let files = [
            (
                "app/wrangler.toml",
                "name = \"app\"\npages_build_output_dir = \"dist\"\n",
            ),
            (
                "app/docs/threat.toml",
                "reviewed = \"2026-12-09\"\nsummary = \"s\"\n[[surface]]\nname = \"site\"\nkind = \"pages\"\nurl = \"https://app.pages.dev/x\"\naccess = \"public\"\ndata = \"public\"\n",
            ),
        ]
        .map(|(path, text)| (path.to_owned(), text.to_owned()))
        .into();
        let mut reads = Reads::default();
        reads.live.access = Some(Vec::new());
        reads.live.pages = vec![LivePages {
            name: "app".into(),
            domains: Vec::new(),
        }];
        reads
            .previews
            .insert("app".into(), "https://abc.app.pages.dev".into());
        let urls: Vec<String> = reads
            .check_of(&files)
            .targets()
            .into_iter()
            .map(|t| t.url)
            .collect();
        assert_eq!(
            urls,
            ["https://app.pages.dev/x", "https://abc.app.pages.dev"]
        );
        reads.probes = urls
            .into_iter()
            .zip([200, 404])
            .map(|(url, status)| probe(url, status, std::iter::empty(), None))
            .collect();
        let report = PublicSurfacesReport::of(&files, AT.into(), reads);
        assert_eq!(report.errors, Vec::<String>::new());
        assert_eq!((report.asked, report.mismatches.len()), (2, 2));
        assert!(report.mismatches[0].contains("is public but doesn't send"));
        assert!(report.mismatches[1].contains("answered 404"));
    }

    /// Every way the account can differ from the code.
    #[test]
    fn reports_what_the_code_does_not_define() {
        let files = [
            (
                "api/wrangler.toml",
                "name = \"api\"\nmain = \"x.mjs\"\nworkers_dev = false\npreview_urls = false\nroute = \"api.example.com/*\"\n",
            ),
            (
                "standards/resources.toml",
                "[[keep]]\nname = \"by-hand\"\n",
            ),
        ]
        .map(|(path, text)| (path.to_owned(), text.to_owned()))
        .into();
        let mut reads = Reads::default();
        reads.live.workers = vec![
            worker("api", true),
            worker("stray", false),
            worker("by-hand", false),
        ];
        reads.live.pages = vec![LivePages {
            name: "old-site".into(),
            domains: Vec::new(),
        }];
        reads.live.access = Some(vec![LiveAccessApp {
            name: "hand".into(),
            domain: "x.example.com".into(),
        }]);
        assert_eq!(reads.keep("Workers", Ok(1)), Some(1));
        let failed: Option<u32> = reads.keep("Pages projects", Err("HTTP 503".into()));
        assert_eq!(failed, None);

        let report = PublicSurfacesReport::of(&files, AT.into(), reads);
        assert_eq!(report.errors, ["Pages projects: HTTP 503"]);
        assert_eq!(report.warnings.len(), 1);
        assert!(report.warnings[0].starts_with("Worker `by-hand`"));
        let expected = [
            "THR-012 api/wrangler.toml: route host api.example.com",
            "Worker `api` has public preview URLs on",
            "Worker `stray` is deployed",
            "Pages project `old-site` is deployed",
            "Access application `hand`",
        ];
        assert_eq!(report.findings.len(), expected.len());
        for (found, start) in report.findings.iter().zip(expected) {
            assert!(found.starts_with(start), "{found}");
        }
    }
}
