//! The repo files the public surfaces inventory reads, and the inventory
//! made from their text. `risk surfaces` reads them from the working tree;
//! the job engine (`operate/job_engine`) builds them in and compares them
//! with the live account on a schedule. No I/O.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;

use crate::{
    Domain, EntryText, IacHost, Inventory, LiveAccount, ModelText, RISKS_DIR, Sources, THREAT_FILE,
    ThreatFile, inventory, is_model_file, parse_wrangler,
};

/// The `infra` stacks' synthesized `OpenTofu`, one folder per stack.
const INFRA_OUT: &str = "infra/out/";
/// One file per domain name held.
const DOMAINS: &str = "infra/docs/domains/";
/// Resources kept by hand or retired (standards/docs/resources.md).
pub(crate) const RESOURCES: &str = "standards/resources.toml";

/// `OpenTofu` resource types that make a host public or put one behind
/// Access, with the attribute holding the host.
const HOST_RESOURCES: &[(&str, &str)] = &[
    ("cloudflare_dns_record", "name"),
    ("cloudflare_workers_custom_domain", "hostname"),
    ("cloudflare_workers_route", "pattern"),
    ("cloudflare_pages_domain", "name"),
    ("cloudflare_zero_trust_access_application", "domain"),
];

/// Whether the inventory reads this repo-relative path.
#[must_use]
pub fn inventory_reads(path: &str) -> bool {
    is_wrangler(path)
        || is_model_file(path)
        || is_stack(path)
        || is_domain(path)
        || path == RESOURCES
}

pub(crate) fn is_wrangler(path: &str) -> bool {
    path.rsplit('/').next() == Some("wrangler.toml")
}

fn is_stack(path: &str) -> bool {
    path.strip_prefix(INFRA_OUT)
        .and_then(|rest| rest.split_once('/'))
        .is_some_and(|(_, file)| file == "main.tf.json")
}

fn is_domain(path: &str) -> bool {
    path.strip_prefix(DOMAINS).is_some_and(|file| {
        !file.contains('/')
            && file != "README.md"
            && Path::new(file)
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("md"))
    })
}

/// The inventory of `files` (repo-relative path to text, those
/// [`inventory_reads`] takes; others are ignored), against the account when
/// `live` is given, and why any file was left out. A threat model that
/// doesn't parse is left out without a word: that is the audit's finding
/// (THR-002), and the hosts it claims show as unclaimed here.
#[must_use]
pub fn inventory_of(
    files: &BTreeMap<String, String>,
    live: Option<&LiveAccount>,
) -> (Inventory, Vec<String>) {
    let mut left_out = Vec::new();
    let mut deployables = Vec::new();
    let mut iac_hosts = Vec::new();
    let mut domains = Vec::new();
    for (path, text) in files {
        if is_wrangler(path) {
            let project = path.split('/').next().unwrap_or_default();
            match parse_wrangler(project, path, text) {
                Ok(found) => deployables.extend(found),
                Err(why) => left_out.push(why),
            }
        } else if is_stack(path) {
            match hosts_in(path, text) {
                Ok(found) => iac_hosts.extend(found),
                Err(why) => left_out.push(why),
            }
        } else if is_domain(path) {
            domains.push(domain_in(path, text));
        }
    }
    domains.sort_by(|a, b| a.name.cmp(&b.name));
    let by_hand = match files.get(RESOURCES).map(|text| by_hand_in(text)) {
        Some(Ok(names)) => names,
        Some(Err(why)) => {
            left_out.push(why);
            Vec::new()
        }
        None => Vec::new(),
    };
    let inventory = inventory(&Sources {
        deployables: &deployables,
        models: &models_in(files),
        iac_hosts: &iac_hosts,
        domains: &domains,
        live,
        by_hand: &by_hand,
    });
    (inventory, left_out)
}

/// Each project's threat model that parses.
pub(crate) fn models_in(files: &BTreeMap<String, String>) -> Vec<(String, ThreatFile)> {
    let projects: BTreeSet<&str> = files
        .keys()
        .filter(|path| is_model_file(path))
        .filter_map(|path| path.split('/').next())
        .collect();
    projects
        .into_iter()
        .filter_map(|project| {
            let entries = format!("{project}/{RISKS_DIR}/");
            let text = ModelText {
                main: files.get(&format!("{project}/{THREAT_FILE}")).cloned(),
                entries: files
                    .iter()
                    .filter_map(|(path, text)| {
                        Some(EntryText {
                            name: path.strip_prefix(&entries)?.to_owned(),
                            text: text.clone(),
                        })
                    })
                    .collect(),
            };
            Some((project.to_owned(), text.parse(project).0?))
        })
        .collect()
}

/// The hosts one `infra` stack defines.
fn hosts_in(path: &str, text: &str) -> Result<Vec<IacHost>, String> {
    let json: Value = serde_json::from_str(text).map_err(|e| format!("{path}: {e}"))?;
    let mut out = Vec::new();
    for (resource, attr) in HOST_RESOURCES {
        let items = json["resource"][resource].as_object();
        for item in items.into_iter().flat_map(|items| items.values()) {
            if let Some(host) = item[attr].as_str() {
                out.push(IacHost {
                    host: route_host(resource, host).to_owned(),
                    resource: (*resource).to_owned(),
                    source: path.to_owned(),
                });
            }
        }
    }
    Ok(out)
}

/// The host a resource names: a Workers route's pattern
/// (`www.jimhillr.com/*`) without its path, anything else as it is.
fn route_host<'a>(resource: &str, host: &'a str) -> &'a str {
    if resource == "cloudflare_workers_route" {
        host.split('/').next().unwrap_or(host)
    } else {
        host
    }
}

/// A domain name held, from its file: the title and what it serves.
fn domain_in(path: &str, text: &str) -> Domain {
    let name = text
        .lines()
        .find_map(|l| l.strip_prefix("# "))
        .or_else(|| path.strip_prefix(DOMAINS))
        .unwrap_or(path);
    Domain {
        name: name.trim().to_owned(),
        file: path.to_owned(),
        serves: serves(text),
    }
}

/// The first sentence of the `**Serves:**` bullet (with its continuation
/// lines), or else of the file's first paragraph, without link targets.
fn serves(text: &str) -> String {
    let body: Vec<&str> = text.lines().skip(1).collect();
    let start = body
        .iter()
        .position(|l| l.contains("**Serves:**"))
        .or_else(|| body.iter().position(|l| !l.trim().is_empty()))
        .unwrap_or(body.len());
    let mut s = String::new();
    for (i, l) in body.iter().enumerate().skip(start) {
        let continues = i == start || (!l.trim().is_empty() && !l.trim_start().starts_with("- "));
        if !continues {
            break;
        }
        s.push(' ');
        s.push_str(l.trim());
    }
    let s = unlink(s.replace("- **Serves:**", "").trim());
    let s = s.split(". ").next().unwrap_or(&s).trim_end_matches('.');
    format!("{s}.")
}

/// `[text](target)` becomes `text`.
fn unlink(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(open) = rest.find('[') {
        let Some(mid) = rest[open..].find("](") else {
            break;
        };
        let Some(close) = rest[open + mid..].find(')') else {
            break;
        };
        out.push_str(&rest[..open]);
        out.push_str(&rest[open + 1..open + mid]);
        rest = &rest[open + mid + close + 1..];
    }
    out.push_str(rest);
    out
}

/// The names `standards/resources.toml` keeps by hand or retires.
fn by_hand_in(text: &str) -> Result<Vec<String>, String> {
    let value: toml::Table = text
        .parse()
        .map_err(|e: toml::de::Error| format!("{RESOURCES}: {}", e.message().trim()))?;
    Ok(["keep", "retired"]
        .iter()
        .filter_map(|k| value.get(*k)?.as_array())
        .flatten()
        .filter_map(|e| Some(e.get("name")?.as_str()?.to_owned()))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(of: &[(&str, &str)]) -> BTreeMap<String, String> {
        of.iter()
            .map(|(path, text)| ((*path).to_owned(), (*text).to_owned()))
            .collect()
    }

    #[test]
    fn reads_only_the_inventorys_files() {
        for path in [
            "pane/cloudflare/wrangler.toml",
            "pane/docs/threat.toml",
            "pane/docs/risks/surfaces/api.toml",
            "infra/out/cloudflare/main.tf.json",
            "infra/docs/domains/jimhillr-com.md",
            "standards/resources.toml",
        ] {
            assert!(inventory_reads(path), "{path}");
        }
        for path in [
            "pane/mise.toml",
            "pane/docs/risks/README.md",
            "infra/out/cloudflare/imports.json",
            "infra/docs/domains/README.md",
            "pane/resources.toml",
        ] {
            assert!(!inventory_reads(path), "{path}");
        }
    }

    #[test]
    fn a_route_names_its_host_without_the_path() {
        assert_eq!(
            route_host("cloudflare_workers_route", "www.jimhillr.com/*"),
            "www.jimhillr.com"
        );
        assert_eq!(
            route_host(
                "cloudflare_zero_trust_access_application",
                "www.jimhillr.com/preview"
            ),
            "www.jimhillr.com/preview"
        );
    }

    #[test]
    fn says_what_a_domain_serves() {
        assert_eq!(unlink("a [b](c) d [e](f)"), "a b d e");
        assert_eq!(
            serves("# x\n\nOut of scope. Jim holds it\nthere.\n"),
            "Out of scope."
        );
    }

    /// The endpoint is in its own file, and a kept Worker is only a warning.
    #[test]
    fn the_inventory_joins_every_file() {
        let files = files(&[
            (
                "api/wrangler.toml",
                "name = \"jimhillr-api\"\nmain = \"x.mjs\"\nworkers_dev = true\npreview_urls = false\n",
            ),
            (
                "api/docs/threat.toml",
                "reviewed = \"2026-12-09\"\nsummary = \"s\"\n[[surface]]\nname = \"api\"\nkind = \"worker\"\nurl = \"https://jimhillr-api.acct.workers.dev/health\"\naccess = \"public\"\ndata = \"public\"\n",
            ),
            (
                "api/docs/risks/endpoints/health.toml",
                "surface = \"api\"\npath = \"/health\"\nmethods = [\"GET\"]\n",
            ),
            (
                "standards/resources.toml",
                "[[keep]]\nname = \"by-hand\"\n[[retired]]\nname = \"old\"\n",
            ),
        ]);
        let live = LiveAccount {
            subdomain: Some("acct".into()),
            workers: ["jimhillr-api", "by-hand", "stray"]
                .map(|name| crate::LiveWorker {
                    name: name.into(),
                    workers_dev: true,
                    previews: false,
                })
                .into(),
            pages: Vec::new(),
            access: Some(Vec::new()),
        };
        let (inv, left_out) = inventory_of(&files, Some(&live));
        assert_eq!(left_out, Vec::<String>::new());
        assert_eq!(inv.findings, Vec::new());
        assert_eq!(inv.endpoints[0].path, "/health");
        let (warned, found): (Vec<_>, Vec<_>) = inv
            .live_findings
            .iter()
            .partition(|f| f.starts_with("warning:"));
        assert!(warned.len() == 1 && warned[0].contains("`by-hand`"));
        assert!(found.len() == 1 && found[0].contains("`stray`"));
    }

    #[test]
    fn a_file_that_cannot_be_read_is_named() {
        let files = files(&[
            ("api/wrangler.toml", "name ="),
            ("infra/out/cloudflare/main.tf.json", "{"),
            ("standards/resources.toml", "[[keep"),
        ]);
        let (_, left_out) = inventory_of(&files, None);
        assert_eq!(left_out.len(), 3, "{left_out:?}");
        for path in files.keys() {
            assert!(left_out.iter().any(|why| why.starts_with(path)), "{path}");
        }
    }
}
