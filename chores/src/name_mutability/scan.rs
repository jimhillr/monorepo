//! The fixed names in a `wrangler.toml`: the Worker or Pages project name,
//! D1 database names, R2 bucket names, queue names and Container
//! application names, at the top level and
//! in each `[env.*]` table.

use serde::{Deserialize, Serialize};
use toml::{Table, Value};

/// A kind of Cloudflare resource whose name the vendor won't change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Resource {
    Worker,
    Pages,
    D1,
    R2,
    Queue,
    Container,
}

impl Resource {
    /// The resource type its ID must carry ("Resource types").
    pub fn id_type(self) -> &'static str {
        match self {
            Self::Worker | Self::Pages => "sv",
            Self::D1 => "db",
            Self::R2 => "os",
            Self::Queue => "qu",
            Self::Container => "cp",
        }
    }

    /// Whether the file that names it also deploys it, so only one may.
    pub fn has_one_owner(self) -> bool {
        matches!(self, Self::Worker | Self::Pages | Self::Container)
    }

    /// How the audit names it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Worker => "Worker",
            Self::Pages => "Pages project",
            Self::D1 => "D1 database",
            Self::R2 => "R2 bucket",
            Self::Queue => "queue",
            Self::Container => "Container application",
        }
    }
}

/// One fixed name in use.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct FixedName {
    /// The `wrangler.toml` it is in, from the repo root.
    pub file: String,
    pub resource: Resource,
    pub name: String,
}

fn str_at<'a>(table: &'a Table, key: &str) -> Option<&'a str> {
    table.get(key).and_then(Value::as_str)
}

fn tables(value: Option<&Value>) -> impl Iterator<Item = &Table> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_table)
}

fn scan_table(file: &str, table: &Table, out: &mut Vec<FixedName>) {
    let mut push = |resource, name: &str| {
        out.push(FixedName {
            file: file.to_string(),
            resource,
            name: name.to_string(),
        });
    };
    if let Some(name) = str_at(table, "name") {
        let pages = table.contains_key("pages_build_output_dir");
        push(
            if pages {
                Resource::Pages
            } else {
                Resource::Worker
            },
            name,
        );
    }
    for db in tables(table.get("d1_databases")) {
        if let Some(name) = str_at(db, "database_name") {
            push(Resource::D1, name);
        }
    }
    for bucket in tables(table.get("r2_buckets")) {
        if let Some(name) = str_at(bucket, "bucket_name") {
            push(Resource::R2, name);
        }
    }
    // A [[containers]] entry with no `name` gets wrangler's
    // `<worker>-<class>`, which renames with the Worker; a named one is a
    // fixed name.
    for app in tables(table.get("containers")) {
        if let Some(name) = str_at(app, "name") {
            push(Resource::Container, name);
        }
    }
    if let Some(queues) = table.get("queues").and_then(Value::as_table) {
        for side in ["producers", "consumers"] {
            for q in tables(queues.get(side)) {
                if let Some(name) = str_at(q, "queue") {
                    push(Resource::Queue, name);
                }
                if let Some(name) = str_at(q, "dead_letter_queue") {
                    push(Resource::Queue, name);
                }
            }
        }
    }
}

/// The fixed names in one `wrangler.toml`, sorted and without repeats.
pub fn fixed_names(file: &str, text: &str) -> anyhow::Result<Vec<FixedName>> {
    let table: Table = toml::from_str(text).map_err(|e| anyhow::anyhow!("parsing {file}: {e}"))?;
    let mut out = Vec::new();
    scan_table(file, &table, &mut out);
    if let Some(envs) = table.get("env").and_then(Value::as_table) {
        for env in envs.values().filter_map(Value::as_table) {
            scan_table(file, env, &mut out);
        }
    }
    out.sort();
    out.dedup();
    Ok(out)
}
