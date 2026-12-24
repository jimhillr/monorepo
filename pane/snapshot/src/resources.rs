//! The declared side of the resources inventory: what each `wrangler.toml`,
//! each `infra` stack (`infra/out/<stack>/main.tf.json`) and
//! `standards/resources.toml` say should exist. It names resources the way
//! `resources.sh claims` and the weekly sweep do, so the sweep's
//! `report.json` lines up with it ([`read_sweep`]).

use std::path::Path;

use pane_model::resources::{Declared, Resources, SweepReport};
use pane_model::system_map::{Binding, Use};
use serde::Deserialize;
use serde_json::Value;

/// The keep and retired entries, from the repo root.
pub const RESOURCES_TOML: &str = "standards/resources.toml";

/// `OpenTofu` resource types that define a kind the sweep lists, with the
/// attribute holding the live name (`IAC_TYPES` in `resources.sh`).
const IAC_TYPES: &[(&str, &str, &str)] = &[
    ("cloudflare_pages_project", "pages", "name"),
    ("cloudflare_workers_script", "worker", "script_name"),
    ("cloudflare_d1_database", "d1", "name"),
    ("cloudflare_workers_kv_namespace", "kv", "title"),
    ("cloudflare_queue", "queue", "queue_name"),
    ("cloudflare_r2_bucket", "r2", "name"),
    ("cloudflare_dns_record", "dns", "name"),
];

#[derive(Deserialize, Default)]
struct Wrangler {
    name: Option<String>,
    pages_build_output_dir: Option<String>,
    #[serde(default)]
    d1_databases: Vec<Named>,
    #[serde(default)]
    kv_namespaces: Vec<Named>,
    #[serde(default)]
    r2_buckets: Vec<Named>,
    #[serde(default)]
    queues: Queues,
    #[serde(default)]
    durable_objects: DurableObjects,
    #[serde(default)]
    containers: Vec<Named>,
    #[serde(default)]
    services: Vec<Named>,
    #[serde(default)]
    triggers: Triggers,
}

#[derive(Deserialize, Default)]
struct Named {
    name: Option<String>,
    binding: Option<String>,
    database_name: Option<String>,
    bucket_name: Option<String>,
    queue: Option<String>,
    class_name: Option<String>,
    script_name: Option<String>,
    service: Option<String>,
}

#[derive(Deserialize, Default)]
struct Queues {
    #[serde(default)]
    producers: Vec<Named>,
    #[serde(default)]
    consumers: Vec<Named>,
}

#[derive(Deserialize, Default)]
struct DurableObjects {
    #[serde(default)]
    bindings: Vec<Named>,
}

#[derive(Deserialize, Default)]
struct Triggers {
    #[serde(default)]
    crons: Vec<String>,
}

/// Add what the `wrangler.toml` at `rel` (owned by `project`) declares.
///
/// # Errors
///
/// When the file is not valid TOML.
pub fn wrangler(
    out: &mut Resources,
    rel: &str,
    project: &str,
    contents: &str,
) -> Result<(), String> {
    let w: Wrangler = toml::from_str(contents).map_err(|e| format!("{rel}: {e}"))?;
    let Some(name) = w.name else {
        return Ok(());
    };
    let mut add = |kind: &str, n: &str| out.declare(kind, n, Declared::Iac, (project, rel));
    add(
        if w.pages_build_output_dir.is_some() {
            "pages"
        } else {
            "worker"
        },
        &name,
    );
    for d in &w.d1_databases {
        if let Some(db) = &d.database_name {
            add("d1", db);
        }
    }
    for k in &w.kv_namespaces {
        if let Some(b) = &k.binding {
            add("kv", &format!("{name}/{b}"));
        }
    }
    for r in &w.r2_buckets {
        if let Some(b) = &r.bucket_name {
            add("r2", b);
        }
    }
    for q in w.queues.producers.iter().chain(&w.queues.consumers) {
        if let Some(q) = &q.queue {
            add("queue", q);
        }
    }
    for d in &w.durable_objects.bindings {
        // A binding to another Worker's class declares nothing new here.
        if let (Some(class), None) = (&d.class_name, &d.script_name) {
            add("durable-object", &format!("{name}/{class}"));
        }
    }
    for c in &w.containers {
        if let Some(app) = &c.name {
            add("container", app);
        }
    }
    for c in &w.triggers.crons {
        add("cron", &format!("{name}/{c}"));
    }
    Ok(())
}

/// The service bindings in the `wrangler.toml` at `rel`: which other Workers
/// this one can call.
///
/// # Errors
///
/// When the file is not valid TOML.
pub fn bindings(rel: &str, contents: &str) -> Result<Vec<Binding>, String> {
    let w: Wrangler = toml::from_str(contents).map_err(|e| format!("{rel}: {e}"))?;
    let Some(from) = w.name else {
        return Ok(Vec::new());
    };
    let called = w.services.into_iter().filter_map(|s| s.service);
    Ok(called
        .map(|to| Binding {
            from: from.clone(),
            to,
            source: rel.to_owned(),
        })
        .collect())
}

/// What the `wrangler.toml` at `rel` binds or starts besides other Workers:
/// databases, buckets, queues, Durable Objects and Containers.
///
/// # Errors
///
/// When the file is not valid TOML.
pub fn uses(rel: &str, contents: &str) -> Result<Vec<Use>, String> {
    let w: Wrangler = toml::from_str(contents).map_err(|e| format!("{rel}: {e}"))?;
    let Some(name) = w.name else {
        return Ok(Vec::new());
    };
    let kind = if w.pages_build_output_dir.is_some() {
        "pages"
    } else {
        "worker"
    };
    let me = format!("{kind}:{name}");
    let mut found = Vec::new();
    let mut add = |from: &str, to: String| {
        found.push(Use {
            from: from.to_owned(),
            to,
            source: rel.to_owned(),
        });
    };
    for db in w
        .d1_databases
        .iter()
        .filter_map(|d| d.database_name.as_ref())
    {
        add(&me, format!("d1:{db}"));
    }
    for binding in w.kv_namespaces.iter().filter_map(|k| k.binding.as_ref()) {
        add(&me, format!("kv:{name}/{binding}"));
    }
    for bucket in w.r2_buckets.iter().filter_map(|r| r.bucket_name.as_ref()) {
        add(&me, format!("r2:{bucket}"));
    }
    for queue in w.queues.producers.iter().filter_map(|q| q.queue.as_ref()) {
        add(&me, format!("queue:{queue}"));
    }
    for queue in w.queues.consumers.iter().filter_map(|q| q.queue.as_ref()) {
        add(&format!("queue:{queue}"), me.clone());
    }
    for d in &w.durable_objects.bindings {
        if let Some(class) = &d.class_name {
            let owner = d.script_name.as_ref().unwrap_or(&name);
            add(&me, format!("durable-object:{owner}/{class}"));
        }
    }
    for c in &w.containers {
        if let Some(app) = &c.name {
            // A Container is started by its Durable Object class.
            let class = c.class_name.as_ref();
            let starter = class.map(|class| format!("durable-object:{name}/{class}"));
            add(starter.as_ref().unwrap_or(&me), format!("container:{app}"));
        }
    }
    Ok(found)
}

/// Add what an infra stack's synthesized `main.tf.json` at `rel` defines.
///
/// # Errors
///
/// When the file is not valid JSON.
pub fn infra_stack(out: &mut Resources, rel: &str, contents: &str) -> Result<(), String> {
    let tf: Value = serde_json::from_str(contents).map_err(|e| format!("{rel}: {e}"))?;
    let Some(types) = tf.get("resource").and_then(Value::as_object) else {
        return Ok(());
    };
    for (rtype, by_name) in types {
        let Some(by_name) = by_name.as_object() else {
            continue;
        };
        let mapped = IAC_TYPES.iter().find(|(t, _, _)| t == rtype);
        for (key, body) in by_name {
            let (kind, name) = match mapped {
                Some((_, kind, attr)) => (
                    *kind,
                    body.get(*attr)
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                        .unwrap_or(key),
                ),
                None => (rtype.as_str(), key.as_str()),
            };
            out.declare(kind, name, Declared::Iac, ("infra", rel));
        }
    }
    Ok(())
}

#[derive(Deserialize, Default)]
struct Entries {
    #[serde(default)]
    keep: Vec<Entry>,
    #[serde(default)]
    retired: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    kind: String,
    name: String,
}

/// Add the `[[keep]]` and `[[retired]]` entries of `standards/resources.toml`.
///
/// # Errors
///
/// When the file is not valid TOML or an entry lacks its kind or name.
pub fn entries(out: &mut Resources, contents: &str) -> Result<(), String> {
    let e: Entries = toml::from_str(contents).map_err(|e| format!("{RESOURCES_TOML}: {e}"))?;
    for k in &e.keep {
        out.declare(&k.kind, &k.name, Declared::Keep, ("", RESOURCES_TOML));
    }
    for r in &e.retired {
        out.declare(&r.kind, &r.name, Declared::Retired, ("", RESOURCES_TOML));
    }
    Ok(())
}

/// Whether `rel` is an infra stack's synthesized output.
#[must_use]
pub fn is_infra_stack(rel: &str) -> bool {
    rel.strip_prefix("infra/out/")
        .and_then(|r| r.strip_suffix("/main.tf.json"))
        .is_some_and(|stack| !stack.is_empty() && !stack.contains('/'))
}

/// Read the weekly sweep's `report.json` at `path`.
///
/// # Errors
///
/// When the file can.t be read or isn.t the sweep.s JSON.
pub fn read_sweep(path: &Path) -> Result<SweepReport, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pane_model::resources::Declared;

    const MERGER: &str = r#"
name = "jimhillr-merger"
[[d1_databases]]
binding = "DB"
database_name = "jimhillr-store"
[[kv_namespaces]]
binding = "CACHE"
[[durable_objects.bindings]]
name = "COORDINATOR"
class_name = "Coordinator"
[[durable_objects.bindings]]
name = "OTHER"
class_name = "Remote"
script_name = "someone-else"
[[queues.producers]]
queue = "jobs"
binding = "JOBS"
[[containers]]
name = "jhr-cp-p1-aaaaaaaa"
class_name = "Coordinator"
[[services]]
binding = "REVIEWER"
service = "jimhillr-forge-reviewer"
[[r2_buckets]]
binding = "B"
bucket_name = "jimhillr-backups"
[triggers]
crons = ["*/5 * * * *"]
"#;

    fn names(r: &Resources) -> Vec<String> {
        r.rows
            .iter()
            .map(|x| format!("{} {}", x.kind, x.name))
            .collect()
    }

    #[test]
    fn wrangler_declares_the_worker_and_its_bindings() -> Result<(), String> {
        let mut r = Resources::default();
        wrangler(&mut r, "forge/merger/wrangler.toml", "forge", MERGER)?;
        r.sort();
        assert_eq!(
            names(&r),
            [
                "container jhr-cp-p1-aaaaaaaa",
                "cron jimhillr-merger/*/5 * * * *",
                "d1 jimhillr-store",
                "durable-object jimhillr-merger/Coordinator",
                "kv jimhillr-merger/CACHE",
                "queue jobs",
                "r2 jimhillr-backups",
                "worker jimhillr-merger",
            ]
        );
        assert!(r.rows.iter().all(|x| x.projects == ["forge"]));
        Ok(())
    }

    #[test]
    fn bindings_say_which_workers_a_worker_calls() -> Result<(), String> {
        let found = bindings("forge/merger/wrangler.toml", MERGER)?;
        assert_eq!(
            found,
            [Binding {
                from: "jimhillr-merger".to_owned(),
                to: "jimhillr-forge-reviewer".to_owned(),
                source: "forge/merger/wrangler.toml".to_owned(),
            }]
        );
        assert_eq!(bindings("b", "main = \"x.js\"\n")?, []);
        assert!(bindings("c", "name = ").is_err());
        Ok(())
    }

    #[test]
    fn uses_say_what_a_worker_keeps_and_starts() -> Result<(), String> {
        let arrows = |text: &str| -> Result<Vec<String>, String> {
            let found = uses("forge/merger/wrangler.toml", text)?;
            Ok(found
                .iter()
                .map(|u| format!("{} > {}", u.from, u.to))
                .collect())
        };
        assert_eq!(
            arrows(MERGER)?,
            [
                "worker:jimhillr-merger > d1:jimhillr-store",
                "worker:jimhillr-merger > kv:jimhillr-merger/CACHE",
                "worker:jimhillr-merger > r2:jimhillr-backups",
                "worker:jimhillr-merger > queue:jobs",
                "worker:jimhillr-merger > durable-object:jimhillr-merger/Coordinator",
                "worker:jimhillr-merger > durable-object:someone-else/Remote",
                "durable-object:jimhillr-merger/Coordinator > container:jhr-cp-p1-aaaaaaaa",
            ]
        );
        let site = "name = \"site\"\npages_build_output_dir = \"dist\"\n\
                    [[queues.consumers]]\nqueue = \"jobs\"\n[[containers]]\nname = \"box\"\n";
        assert_eq!(
            arrows(site)?,
            ["queue:jobs > pages:site", "pages:site > container:box"]
        );
        assert_eq!(arrows("main = \"x.js\"\n")?, Vec::<String>::new());
        assert!(arrows("name = ").is_err());
        Ok(())
    }

    #[test]
    fn pages_and_nameless_files() -> Result<(), String> {
        let mut r = Resources::default();
        wrangler(
            &mut r,
            "a/wrangler.toml",
            "a",
            "name = \"site\"\npages_build_output_dir = \"dist\"\n",
        )?;
        wrangler(&mut r, "b/wrangler.toml", "b", "main = \"x.js\"\n")?;
        assert_eq!(names(&r), ["pages site"]);
        assert!(wrangler(&mut r, "c/wrangler.toml", "c", "name = ").is_err());
        Ok(())
    }

    #[test]
    fn infra_maps_known_types_and_keeps_the_rest() -> Result<(), String> {
        let mut r = Resources::default();
        let tf = r#"{"resource": {
            "cloudflare_d1_database": {"store": {"name": "jimhillr-store"}},
            "cloudflare_zero_trust_access_application": {"pane": {"name": "pane"}},
            "github_repository": {"monorepo": {}}
        }}"#;
        infra_stack(&mut r, "infra/out/cloudflare/main.tf.json", tf)?;
        r.sort();
        assert_eq!(
            names(&r),
            [
                "cloudflare_zero_trust_access_application pane",
                "d1 jimhillr-store",
                "github_repository monorepo",
            ]
        );
        assert!(r.rows.iter().all(|x| x.projects == ["infra"]));
        Ok(())
    }

    #[test]
    fn keep_and_retired_entries() -> Result<(), String> {
        let mut r = Resources::default();
        entries(
            &mut r,
            "[[keep]]\nkind = \"pages\"\nname = \"landing\"\n[[retired]]\nkind = \"pages\"\nname = \"old\"\nurl = \"x\"\n[iac]\nmanaged = []\n",
        )?;
        assert_eq!(r.rows[0].declared, Declared::Keep);
        assert_eq!(r.rows[1].declared, Declared::Retired);
        assert_eq!(r.rows[0].projects, Vec::<String>::new());
        Ok(())
    }

    #[test]
    fn infra_stack_paths() {
        assert!(is_infra_stack("infra/out/github/main.tf.json"));
        assert!(!is_infra_stack("infra/out/main.tf.json"));
        assert!(!is_infra_stack("infra/out/a/b/main.tf.json"));
        assert!(!is_infra_stack("other/out/a/main.tf.json"));
    }
}
