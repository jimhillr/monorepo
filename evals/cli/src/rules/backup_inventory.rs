//! `backup-inventory` (RELY-004): every D1 database and KV namespace a
//! `wrangler.toml` names has its own row, with a recovery tier, in the
//! backup inventory. A database made in an `infra` stack has no name this
//! can read, so one there fails too.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow};

use super::Checked;
use crate::check::{SKIP_DIRS, top_level_dirs};

const INVENTORY: &str = "reliability/docs/backups/inventory.md";
const STACKS: &str = "infra/src/stacks";

/// The binding lists in a `wrangler.toml`, and the key that names each store.
/// A KV namespace has no name there but its binding.
const STORES: [(&str, &str, &str); 2] = [
    ("d1_databases", "database_name", "D1 database"),
    ("kv_namespaces", "binding", "KV namespace"),
];

/// What a stack's code says when it makes a store.
const MADE_IN_CODE: [&str; 2] = ["d1database", "workerskvnamespace"];

pub fn check(root: &Path) -> Result<Checked> {
    let inventory =
        fs::read_to_string(root.join(INVENTORY)).with_context(|| format!("reading {INVENTORY}"))?;
    let stores = stores(root)?;
    let mut problems: Vec<String> = stores
        .iter()
        .filter(|(name, _)| !has_row(&inventory, name))
        .map(|(name, found)| format!("{found} `{name}` has no row with a tier in {INVENTORY}"))
        .collect();
    problems.extend(made_in_code(&root.join(STACKS))?);
    Ok(Checked {
        count: stores.len(),
        what: "databases",
        problems,
    })
}

/// Each store by name, with its kind and the file that names it.
fn stores(root: &Path) -> Result<BTreeMap<String, String>> {
    let mut stores = BTreeMap::new();
    let mut folders: Vec<PathBuf> = top_level_dirs(root)?
        .into_iter()
        .map(|dir| root.join(dir))
        .collect();
    while let Some(folder) = folders.pop() {
        for entry in
            fs::read_dir(&folder).with_context(|| format!("listing {}", folder.display()))?
        {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if entry.file_type()?.is_dir() {
                if !name.starts_with('.') && !SKIP_DIRS.contains(&name.as_str()) {
                    folders.push(entry.path());
                }
            } else if name == "wrangler.toml" {
                let path = entry.path();
                let shown = path.strip_prefix(root).unwrap_or(&path).display();
                let text = fs::read_to_string(&path).with_context(|| format!("reading {shown}"))?;
                let file: toml::Table =
                    toml::from_str(&text).map_err(|e| anyhow!("{shown}: {}", e.message()))?;
                for (store, kind) in named(&file) {
                    let store =
                        store.with_context(|| format!("a {kind} in {shown} has no name"))?;
                    stores.insert(store.to_string(), format!("{kind} in {shown}"));
                }
            }
        }
    }
    Ok(stores)
}

/// Every store in the file, in its `[env.<name>]` tables too: the name, or
/// `None` when it has none, and the kind.
fn named(table: &toml::Table) -> Vec<(Option<&str>, &'static str)> {
    let mut found = Vec::new();
    for (list, key, kind) in STORES {
        let entries = table.get(list).and_then(toml::Value::as_array);
        found.extend(
            entries
                .into_iter()
                .flatten()
                .map(|entry| (entry.get(key).and_then(toml::Value::as_str), kind)),
        );
    }
    let envs = table.get("env").and_then(toml::Value::as_table);
    for env in envs.into_iter().flat_map(toml::Table::values) {
        if let Some(env) = env.as_table() {
            found.extend(named(env));
        }
    }
    found
}

/// Whether a row's first cell (What) names `store` and its third (Tier) is a
/// tier, 0 to 4.
fn has_row(inventory: &str, store: &str) -> bool {
    let store = format!("`{store}`");
    inventory.lines().any(|line| {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        // The line starts with a `|`, so the first cell is the second part.
        matches!(cells.as_slice(), ["", what, _, tier, ..]
            if what.contains(&store) && matches!(*tier, "0" | "1" | "2" | "3" | "4"))
    })
}

fn made_in_code(stacks: &Path) -> Result<Vec<String>> {
    let mut problems = Vec::new();
    for entry in fs::read_dir(stacks).with_context(|| format!("listing {STACKS}"))? {
        let path = entry?.path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let text =
            fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
        let text = text.to_lowercase().replace('_', "");
        if MADE_IN_CODE.iter().any(|made| text.contains(made)) {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            problems.push(format!(
                "{STACKS}/{name} makes a database, which this check can't match to a row yet"
            ));
        }
    }
    Ok(problems)
}

#[cfg(test)]
mod tests {
    use evals_model::{ResultStatus, Rule};

    use super::*;

    const ROWS: &str = "\
| What | Owner | Tier | Backup | Restore |
| --- | --- | --- | --- | --- |
| D1 `books` (orders) | shop | 1 | nightly | copy of `gate` |
| KV `CACHE` | shop | 4 | none | none |
";
    const WRANGLER: &str = "[[d1_databases]]\nbinding = \"DB\"\ndatabase_name = \"books\"\n\
        [[kv_namespaces]]\nbinding = \"CACHE\"\nid = \"x\"\n";

    fn write(root: &Path, path: &str, text: &str) -> Result<()> {
        let path = root.join(path);
        fs::create_dir_all(path.parent().context("a folder")?)?;
        Ok(fs::write(path, text)?)
    }

    fn repo() -> Result<tempfile::TempDir> {
        let dir = tempfile::tempdir()?;
        write(dir.path(), INVENTORY, ROWS)?;
        write(dir.path(), "shop/api/wrangler.toml", WRANGLER)?;
        write(dir.path(), "infra/src/stacks/zones.rs", "fn zones() {}")?;
        Ok(dir)
    }

    fn run(root: &Path) -> (ResultStatus, String) {
        super::super::run(Rule::BackupInventory, root, None)
    }

    #[test]
    fn passes_when_every_store_has_a_row() -> Result<()> {
        let dir = repo()?;
        // Build output is not read.
        write(dir.path(), "shop/target/wrangler.toml", "not toml")?;
        let expected = (ResultStatus::Pass, "2 databases checked".to_string());
        assert_eq!(run(dir.path()), expected);
        Ok(())
    }

    #[test]
    fn a_store_without_its_own_row_fails() -> Result<()> {
        let dir = repo()?;
        // `gate` is only in another row's Restore cell.
        let env = "[[env.live.d1_databases]]\nbinding = \"DB\"\ndatabase_name = \"gate\"\n";
        write(dir.path(), "forge/wrangler.toml", env)?;
        let (status, note) = run(dir.path());
        assert_eq!(status, ResultStatus::Fail);
        assert!(
            note.starts_with("D1 database in forge/wrangler.toml `gate` has no row"),
            "{note}"
        );
        Ok(())
    }

    #[test]
    fn a_row_with_no_tier_fails() -> Result<()> {
        let dir = repo()?;
        write(
            dir.path(),
            INVENTORY,
            &ROWS.replace("| shop | 1 |", "| shop | ? |"),
        )?;
        assert_eq!(run(dir.path()).0, ResultStatus::Fail);
        Ok(())
    }

    #[test]
    fn a_database_made_in_a_stack_fails() -> Result<()> {
        let dir = repo()?;
        let stack = "infra/src/stacks/data.rs";
        for made in [
            "CloudflareD1Database::new",
            "cloudflare_workers_kv_namespace",
        ] {
            write(dir.path(), stack, made)?;
            let (status, note) = run(dir.path());
            assert_eq!(status, ResultStatus::Fail, "{made}");
            assert!(note.contains(stack), "{note}");
        }
        Ok(())
    }

    /// What it can't read is an error, never a pass.
    #[test]
    fn a_check_that_saw_nothing_is_an_error() -> Result<()> {
        let dir = repo()?;
        let wrangler = "shop/api/wrangler.toml";
        write(dir.path(), wrangler, "name = \"shop\"")?;
        let (status, note) = run(dir.path());
        assert_eq!(
            (status, note.as_str()),
            (ResultStatus::Error, "found no databases to check")
        );
        for broken in ["name = ", "[[d1_databases]]\nbinding = \"DB\"\n"] {
            write(dir.path(), wrangler, broken)?;
            let (status, note) = run(dir.path());
            assert_eq!(status, ResultStatus::Error);
            assert!(note.contains(wrangler), "{note}");
        }
        fs::remove_file(dir.path().join(INVENTORY))?;
        assert!(run(dir.path()).1.contains(INVENTORY));
        Ok(())
    }
}
