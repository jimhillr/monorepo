//! `chores tenant-export`: one product's tables and rows out of a dump of
//! the shared `jimhillr-products` D1 database, as a `.sql` file that builds
//! them in a new database (decision 0021 item 5).
//!
//! It reads a dump from `wrangler d1 export jimhillr-products --remote
//! --output <file>` and makes no calls itself; the filtering is
//! `tenant_store::export`, so the rules for which tables belong to a tenant
//! live with the library that writes them.

use std::fmt::Write as _;
use std::path::PathBuf;

use anyhow::{Context, Result, anyhow};
use tenant_store::Tenant;

#[derive(Debug, clap::Args)]
pub struct Args {
    /// The tenant (product), such as `blue_eel`.
    pub tenant: String,
    /// The dump of the whole database.
    #[arg(long)]
    pub dump: PathBuf,
    /// Where to write the tenant's `.sql` (default: `<tenant>.sql`).
    #[arg(long)]
    pub out: Option<PathBuf>,
}

pub fn run(args: &Args) -> Result<()> {
    let tenant = Tenant::new(&args.tenant).map_err(|e| anyhow!("{e}"))?;
    let dump = std::fs::read_to_string(&args.dump)
        .with_context(|| format!("reading {}", args.dump.display()))?;
    let export = tenant_store::export::export(&dump, &tenant).map_err(|e| anyhow!(e))?;
    let out = args
        .out
        .clone()
        .unwrap_or_else(|| PathBuf::from(format!("{tenant}.sql")));
    std::fs::write(&out, &export.sql).with_context(|| format!("writing {}", out.display()))?;
    print!("{}", summary(&tenant, &export, &out));
    Ok(())
}

fn summary(
    tenant: &Tenant,
    export: &tenant_store::export::Export,
    out: &std::path::Path,
) -> String {
    let mut s = format!("tenant-export: `{tenant}` to {}\n", out.display());
    for (table, rows) in &export.tables {
        let _ = writeln!(s, "  {table}: {rows} rows");
    }
    if !export.skipped.is_empty() {
        let _ = writeln!(s, "  left out: {}", export.skipped.join(", "));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_writes_the_tenant_and_names_what_it_left_out() {
        let dir = tempfile::tempdir().unwrap();
        let dump = dir.path().join("dump.sql");
        std::fs::write(
            &dump,
            "CREATE TABLE f (tenant TEXT NOT NULL, id TEXT, PRIMARY KEY (tenant, id));\n\
             INSERT INTO \"f\" VALUES('blue_eel','a');\n\
             INSERT INTO \"f\" VALUES('bear_down','b');\n\
             CREATE TABLE d1_migrations (id INTEGER PRIMARY KEY, name TEXT);\n",
        )
        .unwrap();
        let out = dir.path().join("blue_eel.sql");
        let args = Args {
            tenant: "blue_eel".to_owned(),
            dump,
            out: Some(out.clone()),
        };
        run(&args).unwrap();
        let sql = std::fs::read_to_string(out).unwrap();
        assert!(sql.contains("'blue_eel','a'"));
        assert!(!sql.contains("bear_down"));
        let bad = Args {
            tenant: "Blue Eel".to_owned(),
            ..args
        };
        assert!(run(&bad).is_err());
    }
}
