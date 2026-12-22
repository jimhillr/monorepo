//! `cost health`: writes `<out>/<product>/health.json` for every product
//! from `runway.json`, the All Free Tier Usage and Billing check files and
//! `standards/money/health.toml` (`design_system` decision 0004).

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use chrono::{DateTime, NaiveDate, Utc};
use cost_model::{
    HEALTH_OVERRIDES_FILE, Health, Meter, MoneySignal, OverridesFile, billing_meters, health,
    parse_overrides, usage_meters,
};

use crate::check;

/// What `cost health` reads.
pub struct Inputs<'a> {
    pub runway: &'a Path,
    pub usage: Option<&'a Path>,
    pub billing: Option<&'a Path>,
    pub now: DateTime<Utc>,
}

/// Writes one `health.json` per product and returns what it wrote.
///
/// `runway.json` must exist: without it every bar would hide the money
/// signal. A usage or billing file that is missing (the job didn't run or
/// had no credentials) gives no meters, so capacity reads as `unknown`.
pub fn write_all(root: &Path, inputs: &Inputs, out: &Path) -> Result<Vec<(PathBuf, Health)>> {
    let runway: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(inputs.runway)
            .with_context(|| format!("reading {}", inputs.runway.display()))?,
    )
    .with_context(|| format!("parsing {}", inputs.runway.display()))?;
    let money = MoneySignal::from_runway(&runway);
    let mut capacity: Vec<Meter> = Vec::new();
    if let Some(text) = read_optional(inputs.usage)? {
        let usage: serde_json::Value =
            serde_json::from_str(&text).context("parsing the usage file")?;
        capacity.extend(usage_meters(&usage));
    }
    if let Some(text) = read_optional(inputs.billing)? {
        capacity.extend(billing_meters(&text));
    }
    let overrides = overrides(root)?;
    let today = inputs.now.date_naive();
    let as_of = inputs.now.format("%Y-%m-%dT%H:%M:%SZ").to_string();

    let mut written = Vec::new();
    for product in products(root)? {
        let h = health(&product, &money, &capacity, &overrides, today, &as_of);
        let dir = out.join(&product);
        fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
        let path = dir.join("health.json");
        fs::write(&path, serde_json::to_string_pretty(&h)? + "\n")
            .with_context(|| format!("writing {}", path.display()))?;
        written.push((path, h));
    }
    Ok(written)
}

fn read_optional(path: Option<&Path>) -> Result<Option<String>> {
    let Some(path) = path else { return Ok(None) };
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            eprintln!(
                "cost health: {} not found; its meters are left out",
                path.display()
            );
            Ok(None)
        }
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

fn overrides(root: &Path) -> Result<OverridesFile> {
    let path = root.join(HEALTH_OVERRIDES_FILE);
    if !path.is_file() {
        return Ok(OverridesFile::default());
    }
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    parse_overrides(&text).map_err(|e| anyhow::anyhow!("{HEALTH_OVERRIDES_FILE}: {e}"))
}

/// Every top-level project whose `docs/project.toml` says
/// `plane = "product"`, except retired ones.
fn products(root: &Path) -> Result<Vec<String>> {
    let mut products = Vec::new();
    for name in check::projects(root)? {
        let path = root.join(&name).join("docs/project.toml");
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let meta: toml::Table =
            toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
        let field = |k: &str| meta.get(k).and_then(toml::Value::as_str);
        if field("plane") == Some("product") && field("phase") != Some("retired") {
            products.push(name);
        }
    }
    if products.is_empty() {
        bail!("no product projects under {}", root.display());
    }
    Ok(products)
}

/// The `--today` style date for tests and reruns.
pub fn parse_now(text: &str) -> Result<DateTime<Utc>> {
    if let Ok(t) = DateTime::parse_from_rfc3339(text) {
        return Ok(t.with_timezone(&Utc));
    }
    let day: NaiveDate = text
        .parse()
        .with_context(|| format!("--now {text:?}: want RFC 3339 or YYYY-MM-DD"))?;
    Ok(day.and_hms_opt(0, 0, 0).unwrap_or_default().and_utc())
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn write(root: &Path, rel: &str, text: &str) -> std::io::Result<()> {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, text)
    }

    fn project(root: &Path, name: &str, plane: &str, phase: &str) -> std::io::Result<()> {
        write(root, &format!("{name}/mise.toml"), "")?;
        write(
            root,
            &format!("{name}/docs/project.toml"),
            &format!("name = \"{name}\"\nplane = \"{plane}\"\nphase = \"{phase}\"\n"),
        )
    }

    #[test]
    fn writes_one_file_per_product() -> TestResult {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        project(root, "bear_down", "product", "live")?;
        project(root, "cookbook", "product", "preview")?;
        project(root, "old_app", "product", "retired")?;
        project(root, "pane", "dev", "live")?;
        write(
            root,
            "target/money/runway.json",
            r#"{"status":"out","runway_months":0.0,"low_months":3}"#,
        )?;
        write(
            root,
            "usage.json",
            r#"{"items":[{"item":"Workers requests, busiest day of 7","used":91000,"free":100000,"status":"red"}]}"#,
        )?;
        write(
            root,
            HEALTH_OVERRIDES_FILE,
            "[[override]]\nproduct = \"cookbook\"\nlevel = \"good\"\nreason = \"Load test\"\nuntil = \"2026-12-31\"\n",
        )?;
        let runway = root.join("target/money/runway.json");
        let usage = root.join("usage.json");
        let missing = root.join("no-billing.jsonl");
        let inputs = Inputs {
            runway: &runway,
            usage: Some(&usage),
            billing: Some(&missing),
            now: parse_now("2026-12-22T07:00:00Z")?,
        };
        let out = root.join("target/health");
        let written = write_all(root, &inputs, &out)?;
        let names: Vec<&str> = written.iter().map(|(_, h)| h.product.as_str()).collect();
        assert_eq!(names, ["bear_down", "cookbook"]);
        let bear: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(out.join("bear_down/health.json"))?)?;
        assert_eq!(bear["level"], "critical");
        assert_eq!(bear["mode"], "shed");
        assert_eq!(bear["money"]["status"], "out");
        assert_eq!(bear["capacity"][0]["projected_pct"], 91.0);
        assert_eq!(bear["override"], serde_json::Value::Null);
        assert_eq!(bear["as_of"], "2026-12-22T07:00:00Z");
        let cook: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(out.join("cookbook/health.json"))?)?;
        assert_eq!(
            (&cook["level"], &cook["mode"]),
            (&"critical".into(), &"normal".into())
        );
        assert_eq!(cook["override"]["reason"], "Load test");
        Ok(())
    }

    #[test]
    fn needs_the_runway() -> TestResult {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        project(root, "bear_down", "product", "live")?;
        let missing = root.join("runway.json");
        let inputs = Inputs {
            runway: &missing,
            usage: None,
            billing: None,
            now: parse_now("2026-12-22")?,
        };
        assert!(write_all(root, &inputs, &root.join("out")).is_err());
        Ok(())
    }
}
