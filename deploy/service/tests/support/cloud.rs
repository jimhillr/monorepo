//! What stands in for Cloudflare: it keeps each target's versions, which
//! one is live, and every switch. For GitHub, it serves the signing keys.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use super::{Result, http};

#[derive(Default, Clone)]
pub struct Site {
    pub live: Option<String>,
    pub uploads: u32,
    pub switches: Vec<String>,
}

#[derive(Default)]
struct Sites {
    sites: BTreeMap<String, Site>,
    /// Each target and version whose smoke test fails.
    sick: Vec<(String, String)>,
}

#[derive(Clone)]
pub struct Cloud {
    pub port: u16,
    sites: Arc<Mutex<Sites>>,
}

fn lock(sites: &Mutex<Sites>) -> MutexGuard<'_, Sites> {
    sites.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Cloud {
    /// `keys` is what GitHub would publish to check its tokens with.
    pub fn start(keys: String) -> Result<Self> {
        let sites = Arc::new(Mutex::new(Sites::default()));
        let theirs = Arc::clone(&sites);
        let port = http::serve(move |_, path| match path {
            "/keys/github" => (200, keys.clone()),
            _ => answer(&theirs, path),
        })?;
        Ok(Self { port, sites })
    }

    pub fn site(&self, target: &str) -> Site {
        lock(&self.sites)
            .sites
            .get(target)
            .cloned()
            .unwrap_or_default()
    }

    /// Makes `target`'s `version` fail its smoke test.
    pub fn sicken(&self, target: &str, version: &str) {
        let sick = (target.to_owned(), version.to_owned());
        lock(&self.sites).sick.push(sick);
    }
}

/// `/<action>/<target>?seq=..` or `?version=..`.
fn answer(sites: &Mutex<Sites>, path: &str) -> (u16, String) {
    let (path, query) = path.split_once('?').unwrap_or((path, ""));
    let (action, target) = path
        .trim_start_matches('/')
        .split_once('/')
        .unwrap_or(("", ""));
    let value = |name: &str| {
        query
            .split('&')
            .filter_map(|p| p.split_once('='))
            .find(|(k, _)| *k == name)
            .map_or_else(String::new, |(_, v)| v.to_owned())
    };
    if action == "upload" {
        // Long enough for another call to arrive meanwhile.
        std::thread::sleep(Duration::from_millis(300));
    }
    let mut all = lock(sites);
    let sick = all.sick.contains(&(target.to_owned(), value("version")));
    let site = all.sites.entry(target.to_owned()).or_default();
    match action {
        "live" => (200, serde_json::json!({ "version": site.live }).to_string()),
        "upload" => {
            site.uploads += 1;
            let version = format!("v{}", value("seq"));
            (200, serde_json::json!({ "version": version }).to_string())
        }
        "switch" => {
            site.live = Some(value("version"));
            site.switches.push(value("version"));
            (200, String::new())
        }
        "smoke" if sick => (500, String::new()),
        "smoke" => (200, String::new()),
        _ => (404, String::new()),
    }
}
