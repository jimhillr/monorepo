//! Checks pane's Worker configuration: it serves the Dioxus build as static
//! assets, runs the Worker first for Cloudflare Access enforcement, and stays
//! on the free plan.
use std::fs;
use std::path::Path;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn wrangler() -> Result<toml::Table> {
    Ok(fs::read_to_string("wrangler.toml")?.parse()?)
}

#[test]
fn test_required_files_exist() -> Result {
    for file in [
        "README.md",
        "wrangler.toml",
        "mise.toml",
        ".gitignore",
        "Cargo.lock",
    ] {
        assert!(Path::new(file).exists(), "required file '{file}' not found");
    }
    Ok(())
}

#[test]
fn test_worker_is_named_for_the_repo() -> Result {
    let config = wrangler()?;
    assert_eq!(config["name"].as_str(), Some("jimhillr-pane"));
    assert_eq!(config["main"].as_str(), Some("build/worker/shim.mjs"));
    assert!(config.contains_key("compatibility_date"));
    assert_eq!(config["workers_dev"].as_bool(), Some(true));
    assert_eq!(config["preview_urls"].as_bool(), Some(false));
    assert_eq!(
        config["keep_vars"].as_bool(),
        Some(true),
        "keep_vars = true preserves ACCESS_TEAM and ACCESS_AUD across deploys"
    );
    Ok(())
}

#[test]
fn test_is_a_worker_not_a_pages_project() -> Result {
    let config = wrangler()?;
    assert!(
        !config.contains_key("pages_build_output_dir"),
        "pane is a Worker with static assets now, not a Pages project"
    );
    Ok(())
}

#[test]
fn test_assets_serve_the_web_build_and_run_worker_first() -> Result {
    let config = wrangler()?;
    let assets = config["assets"].as_table().ok_or("[assets] table")?;
    assert_eq!(assets["directory"].as_str(), Some("../web/dist/public"));
    assert_eq!(assets["binding"].as_str(), Some("ASSETS"));
    assert_eq!(
        assets["not_found_handling"].as_str(),
        Some("single-page-application"),
        "Dioxus routes are client side, so unknown paths get index.html"
    );
    assert_eq!(
        assets["run_worker_first"].as_bool(),
        Some(true),
        "all requests run through the Worker first for Access verification"
    );
    Ok(())
}

#[test]
fn test_stays_on_the_free_plan() -> Result {
    let config = wrangler()?;
    for key in ["usage_model", "limits", "logpush"] {
        assert!(!config.contains_key(key), "{key} needs Workers Paid");
    }
    Ok(())
}

#[test]
fn test_build_runs_worker_build() -> Result {
    let config = wrangler()?;
    let command = config["build"]["command"]
        .as_str()
        .ok_or("[build] command")?;
    assert!(command.contains("worker-build --release"));
    Ok(())
}

#[test]
fn test_mise_toml_uses_worker_assets_tasks_and_builds_the_web_app() -> Result {
    let content = fs::read_to_string("mise.toml")?;
    let config: toml::Table = content.parse()?;
    assert!(content.contains("standards/tasks/cloudflare-worker-assets.toml"));
    assert_eq!(
        config["env"]["DEPLOY_URL"].as_str(),
        Some("https://jimhillr-pane.jim-hill-r.workers.dev")
    );
    let release = config["tasks"]["release:assets"]
        .as_table()
        .ok_or("release:assets task")?;
    assert_eq!(release["run"].as_str(), Some("mise run release"));
    assert!(
        !content
            .lines()
            .any(|l| l.starts_with("# deploy-on-every-push")),
        "pane should not redeploy on every push to main (forge decision 0009)"
    );
    Ok(())
}

/// Pane refuses a report for a light its last deploy didn't know, so a
/// change to the list of lights deploys pane, and that deploy asks for
/// every light's latest result (the first Formal verification report was
/// refused, 2026-12-24).
#[test]
fn test_a_new_light_deploys_pane_and_gets_its_report() -> Result {
    let tasks = fs::read_to_string("mise.toml")?;
    assert!(
        tasks
            .lines()
            .any(|l| l == "# affected-by: ../../standards/repo-health.toml")
    );
    let reporter = fs::read_to_string("../../.github/workflows/pane-report.yml")?;
    assert!(reporter.contains("$PANE/version.json"));
    assert!(reporter.contains("[ \"$deployed_by\" = \"$RUN_URL\" ] || exit \"$failed\""));
    Ok(())
}

#[test]
fn test_gitignore_has_cloudflare_entries() -> Result {
    let content = fs::read_to_string(".gitignore")?;
    for entry in [".wrangler/", ".dev.vars", "build/"] {
        assert!(content.contains(entry), ".gitignore missing {entry}");
    }
    Ok(())
}

/// Every workflow the lights read reports to pane: `pane-report.yml` names
/// its file (for the backfill) and its `name:` (for `workflow_run`). A new
/// badge in `standards/repo-health.toml` without them would sit at "No
/// report" (pane decision 0003 point 4).
#[test]
fn test_pane_report_covers_every_light() -> Result {
    let health: pane_model::repo_health::RepoHealth =
        toml::from_str(&fs::read_to_string("../../standards/repo-health.toml")?)?;
    let reporter = fs::read_to_string("../../.github/workflows/pane-report.yml")?;
    let backfill: Vec<&str> = reporter
        .split("WORKFLOWS: >-")
        .nth(1)
        .and_then(|rest| rest.split("\n\njobs:").next())
        .unwrap_or_default()
        .split_whitespace()
        .collect();
    let files = pane_model::lights::workflows(&health);
    assert!(!files.is_empty());
    // These two have no workflow file of ours: the job works them out.
    for derived in [pane_model::lights::DEPENDABOT, pane_model::lights::EVALS] {
        assert!(files.iter().any(|f| f == derived));
        assert!(
            reporter.contains(&format!("report {derived} ")),
            "pane-report.yml should report {derived}"
        );
    }
    let files: Vec<&String> = files.iter().filter(|f| f.ends_with(".yml")).collect();
    for file in &files {
        assert!(
            backfill.contains(&file.as_str()),
            "add {file} to WORKFLOWS in .github/workflows/pane-report.yml"
        );
        let text = fs::read_to_string(format!("../../.github/workflows/{file}"))?;
        let name = text
            .lines()
            .find_map(|l| l.strip_prefix("name: "))
            .ok_or_else(|| format!("{file} has no name"))?;
        assert!(
            reporter.contains(&format!("\n      - {name}\n")),
            "add {name} ({file}) to workflow_run.workflows in .github/workflows/pane-report.yml"
        );
    }
    assert_eq!(
        backfill.len(),
        files.len(),
        "WORKFLOWS lists a workflow the lights don't read"
    );
    Ok(())
}

/// Pane keeps the reports in its own D1 database, named by a resource ID
/// (NAM-202) that has its record, with the migrations the deploy applies.
#[test]
fn test_reports_database_is_declared() -> Result {
    let config = wrangler()?;
    let dbs = config["d1_databases"].as_array().ok_or("no d1_databases")?;
    assert_eq!(dbs.len(), 1, "one D1 database per Worker");
    assert_eq!(dbs[0]["binding"].as_str(), Some("DB"));
    assert_eq!(dbs[0]["migrations_dir"].as_str(), Some("migrations"));
    let name = dbs[0]["database_name"].as_str().ok_or("no database_name")?;
    assert!(name.starts_with("jhr-db-p1-"), "{name}");
    assert!(Path::new(&format!("../docs/resources/{name}.toml")).exists());
    Ok(())
}

#[test]
fn every_product_on_the_strip_is_bound() -> Result {
    let config = wrangler()?;
    let services = config["services"].as_array().ok_or("[[services]]")?;
    for product in pane_model::products::PRODUCTS {
        assert!(
            services
                .iter()
                .any(|s| s["binding"].as_str() == Some(product.binding)),
            "{} has no binding",
            product.name
        );
    }
    Ok(())
}

/// Approve's list comes from the merge gate (`src/gate.rs`).
#[test]
fn the_merge_gate_is_bound() -> Result {
    let gate: toml::Table = fs::read_to_string("../../forge/merger/wrangler.toml")?.parse()?;
    let config = wrangler()?;
    let services = config["services"].as_array().ok_or("[[services]]")?;
    let bound = services
        .iter()
        .find(|s| s["binding"].as_str() == Some("GATE"))
        .ok_or("no GATE binding")?;
    assert_eq!(bound["service"], gate["name"]);
    Ok(())
}

/// `/api/github/*` answered 503 from Dec 18 to 26, 2026 because its App ID and key had
/// names nothing set. The ID is here; the key is named here for Jim's runbook.
#[test]
fn the_github_app_pane_reads_with_is_the_one_it_has() -> Result {
    use pane_cloudflare::github_app::{APP_ID_VAR, APP_KEY_SECRET};
    let id = wrangler()?
        .get("vars")
        .and_then(|v| v.get(APP_ID_VAR))
        .and_then(toml::Value::as_str)
        .map(str::to_owned);
    assert!(id.is_some_and(|id| id.parse::<u64>().is_ok()));
    let runbook = fs::read_to_string("../../standards/docs/runbooks/make-pane-github-app.md")?;
    assert!(runbook.contains(&format!("add `{APP_KEY_SECRET}`, type **Secret**")));
    Ok(())
}
