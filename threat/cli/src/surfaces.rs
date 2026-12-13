//! `threat surfaces`: the public surfaces inventory. Reads every tracked
//! `wrangler.toml`, the `infra` stacks' `main.tf.json`, each project's
//! `docs/threat.toml` and `infra/docs/domains/`, and, with `--live`, an
//! export of the account, then prints every public host and endpoint with
//! what claims it. The rules are in `threat_model::inventory`.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use anyhow::{Context as _, Result};
use serde_json::Value;
use threat_model::{
    Deployable, Domain, IacHost, Inventory, LiveAccount, Sources, THREAT_FILE, ThreatFile,
    inventory, parse_threat_file, parse_wrangler,
};

use crate::check::{projects, tracked};

/// The `infra` stacks' synthesized `OpenTofu`, one folder per stack.
pub const INFRA_OUT: &str = "infra/out";
/// One file per domain name held.
pub const DOMAINS: &str = "infra/docs/domains";
/// Resources kept by hand or retired (standards/docs/resources.md).
pub const RESOURCES: &str = "standards/resources.toml";

/// `OpenTofu` resource types that make a host public or put one behind
/// Access, with the attribute holding the host.
const HOST_RESOURCES: &[(&str, &str)] = &[
    ("cloudflare_dns_record", "name"),
    ("cloudflare_workers_custom_domain", "hostname"),
    ("cloudflare_workers_route", "pattern"),
    ("cloudflare_pages_domain", "name"),
    ("cloudflare_zero_trust_access_application", "domain"),
];

/// Every tracked `wrangler.toml` that deploys something. One that doesn't
/// parse is skipped with a warning on stderr (the deploy would fail first).
pub fn deployables(root: &Path) -> Vec<Deployable> {
    let mut found = Vec::new();
    for path in tracked(root, ".") {
        let path = path.trim_start_matches("./").to_string();
        if !path.ends_with("wrangler.toml") {
            continue;
        }
        let Ok(text) = fs::read_to_string(root.join(&path)) else {
            continue;
        };
        let project = path.split('/').next().unwrap_or_default();
        match parse_wrangler(project, &path, &text) {
            Ok(Some(d)) => found.push(d),
            Ok(None) => {}
            Err(e) => eprintln!("threat surfaces: skipping {e}"),
        }
    }
    found.sort_by(|a, b| a.config.cmp(&b.config));
    found
}

/// Each project's threat model that parses.
pub fn models(root: &Path) -> Result<Vec<(String, ThreatFile)>> {
    let mut out = Vec::new();
    for name in projects(root)? {
        let Ok(text) = fs::read_to_string(root.join(&name).join(THREAT_FILE)) else {
            continue;
        };
        if let Ok(file) = parse_threat_file(&text) {
            out.push((name, file));
        }
    }
    Ok(out)
}

/// The hosts the `infra` stacks define.
pub fn iac_hosts(root: &Path) -> Vec<IacHost> {
    let mut out = Vec::new();
    let Ok(stacks) = fs::read_dir(root.join(INFRA_OUT)) else {
        return out;
    };
    let mut stacks: Vec<_> = stacks.flatten().map(|e| e.file_name()).collect();
    stacks.sort();
    for stack in stacks {
        let source = format!("{INFRA_OUT}/{}/main.tf.json", stack.to_string_lossy());
        let Ok(text) = fs::read_to_string(root.join(&source)) else {
            continue;
        };
        let Ok(json) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        for (resource, attr) in HOST_RESOURCES {
            let Some(items) = json["resource"][resource].as_object() else {
                continue;
            };
            for item in items.values() {
                if let Some(host) = item[attr].as_str() {
                    out.push(IacHost {
                        host: route_host(resource, host).to_string(),
                        resource: (*resource).to_string(),
                        source: source.clone(),
                    });
                }
            }
        }
    }
    out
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

/// The domain names held, from `infra/docs/domains/<name>.md`.
pub fn domains(root: &Path) -> Vec<Domain> {
    let Ok(entries) = fs::read_dir(root.join(DOMAINS)) else {
        return Vec::new();
    };
    let mut out: Vec<Domain> = entries
        .flatten()
        .filter_map(|e| {
            let file = e.file_name().to_string_lossy().into_owned();
            if !Path::new(&file)
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("md"))
                || file == "README.md"
            {
                return None;
            }
            let text = fs::read_to_string(e.path()).ok()?;
            let name = text
                .lines()
                .find_map(|l| l.strip_prefix("# "))
                .unwrap_or(&file)
                .trim()
                .to_string();
            Some(Domain {
                name,
                file: format!("{DOMAINS}/{file}"),
                serves: serves(&text),
            })
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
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
fn by_hand(root: &Path) -> Vec<String> {
    let Ok(text) = fs::read_to_string(root.join(RESOURCES)) else {
        return Vec::new();
    };
    let Ok(value) = text.parse::<toml::Table>() else {
        return Vec::new();
    };
    ["keep", "retired"]
        .iter()
        .filter_map(|k| value.get(*k)?.as_array())
        .flatten()
        .filter_map(|e| Some(e.get("name")?.as_str()?.to_string()))
        .collect()
}

/// Reads everything and builds the inventory.
pub fn load(root: &Path, live: Option<&LiveAccount>) -> Result<Inventory> {
    let deployables = deployables(root);
    let models = models(root)?;
    let iac_hosts = iac_hosts(root);
    let domains = domains(root);
    let by_hand = by_hand(root);
    Ok(inventory(&Sources {
        deployables: &deployables,
        models: &models,
        iac_hosts: &iac_hosts,
        domains: &domains,
        live,
        by_hand: &by_hand,
    }))
}

/// Reads a live export.
pub fn read_live(path: &Path) -> Result<LiveAccount> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))
}

fn cell(s: &str) -> String {
    s.replace('|', "\\|").replace('\n', " ")
}

/// The inventory as Markdown, for a job summary or a terminal.
pub fn render(inv: &Inventory) -> String {
    let mut out = String::from("# Public surfaces\n\n");
    let _ = writeln!(
        out,
        "Generated by `threat surfaces` from each `wrangler.toml`, the `infra` stacks, every `docs/threat.toml` and `infra/docs/domains/`. The rules are under \"Public surfaces\" in standards/docs/security.md.\n"
    );
    out.push_str("## Hosts\n\n");
    let live = inv.live_checked;
    out.push_str(if live {
        "| Host | Kind | Project | Defined in | Claimed by | Access | Data | Live |\n| --- | --- | --- | --- | --- | --- | --- | --- |\n"
    } else {
        "| Host | Kind | Project | Defined in | Claimed by | Access | Data |\n| --- | --- | --- | --- | --- | --- | --- |\n"
    });
    for h in &inv.hosts {
        let _ = write!(
            out,
            "| `{}` | {} | {} | `{}` | {} | {} | {} |",
            h.host,
            h.kind,
            h.project,
            h.source,
            h.surface.as_deref().unwrap_or("**unclaimed**"),
            h.access.as_deref().unwrap_or("?"),
            h.data.as_deref().unwrap_or("?"),
        );
        if live {
            let _ = write!(out, " {} |", h.live.as_deref().unwrap_or("?"));
        }
        out.push('\n');
    }
    out.push_str("\n## Endpoints\n\n| Host | Methods | Path | Access | Data | Surface | Notes |\n| --- | --- | --- | --- | --- | --- | --- |\n");
    for e in &inv.endpoints {
        let _ = writeln!(
            out,
            "| `{}` | {} | `{}` | {} | {} | {}/{} | {} |",
            e.host,
            e.methods,
            e.path,
            e.access,
            e.data,
            e.project,
            e.surface,
            cell(&e.notes)
        );
    }
    out.push_str("\n## Domains held\n\n| Domain | Serves | File |\n| --- | --- | --- |\n");
    for d in &inv.domains {
        let _ = writeln!(out, "| {} | {} | `{}` |", d.name, cell(&d.serves), d.file);
    }
    out.push_str("\n## Findings\n\n");
    if inv.findings.is_empty() && inv.live_findings.is_empty() {
        out.push_str("None.\n");
    }
    for f in &inv.findings {
        let _ = writeln!(out, "- {f}");
    }
    for f in &inv.live_findings {
        let _ = writeln!(out, "- live: {f}");
    }
    out
}

/// What fails the run with `--strict`: THR-012, THR-013 and every live
/// finding except warnings.
pub fn failures(inv: &Inventory) -> usize {
    inv.findings.len()
        + inv
            .live_findings
            .iter()
            .filter(|f| !f.starts_with("warning:"))
            .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, rel: &str, text: &str) -> Result<()> {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, text)?;
        Ok(())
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
    fn test_inventory_from_files() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        write(root, "api/mise.toml", "")?;
        write(
            root,
            "api/wrangler.toml",
            "name = \"jimhillr-api\"\nmain = \"x.mjs\"\nworkers_dev = true\npreview_urls = false\n",
        )?;
        write(
            root,
            "api/docs/threat.toml",
            "reviewed = \"2026-12-09\"\nsummary = \"s\"\n[[surface]]\nname = \"api\"\nkind = \"worker\"\nurl = \"https://jimhillr-api.acct.workers.dev/health\"\naccess = \"public\"\ndata = \"public\"\n[[surface.endpoint]]\npath = \"/health\"\nmethods = [\"GET\"]\n",
        )?;
        write(
            root,
            "infra/out/cloudflare/main.tf.json",
            r#"{"resource":{"cloudflare_zero_trust_access_application":{"a":{"domain":"x.example.com"}},"cloudflare_dns_record":{"b":{"name":"www.example.com"}}}}"#,
        )?;
        write(
            root,
            "infra/docs/domains/example-com.md",
            "# example.com\n\n- **Registrar:** x.\n- **Serves:** the apex and\n  `www`. Later more.\n",
        )?;
        let inv = load(root, None)?;
        let hosts: Vec<&str> = inv.hosts.iter().map(|h| h.host.as_str()).collect();
        assert_eq!(hosts, ["jimhillr-api.acct.workers.dev", "www.example.com"]);
        assert_eq!(inv.endpoints.len(), 1);
        assert_eq!(inv.domains[0].serves, "the apex and `www`.");
        assert_eq!(unlink("a [b](c) d [e](f)"), "a b d e");
        assert_eq!(
            serves("# x\n\nOut of scope. Jim holds it\nthere.\n"),
            "Out of scope."
        );
        // The DNS record no surface claims.
        assert_eq!(failures(&inv), 1);
        let md = render(&inv);
        assert!(
            md.contains("| `/health` | public | public | api/api |"),
            "{md}"
        );
        assert!(md.contains("**unclaimed**"), "{md}");
        Ok(())
    }
}
