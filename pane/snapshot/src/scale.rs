//! The Scale page's data: `cost/pricing/` and each top-level project's
//! plane, phase and `[traffic]` table, priced by
//! [`pane_model::scale::build_scale`] (pane decision 0004).

use std::fs;
use std::path::Path;

use cost_model::{COST_FILE, DEFAULT_TRAFFIC_FILE, PRICING_DIR, PriceFile, SCALES_FILE, Traffic};
use pane_model::scale::{ProjectInput, ScalePage, build_scale};

/// Files in `cost/pricing/` that aren't a vendor's prices.
const NOT_PRICES: [&str; 2] = ["scales.toml", "default-traffic.toml"];

/// The Scale page for the checkout at `root`, over the top-level projects
/// in `roots`. A checkout without `cost/pricing/scales.toml` (a test
/// fixture) gets an empty page; a pricing, project or cost file that doesn't
/// parse fails the snapshot, so pane never shows a cheaper suite than the
/// files say.
///
/// # Errors
///
/// The file and what is wrong with it.
pub fn page(root: &Path, roots: &[String]) -> Result<ScalePage, String> {
    let Some(scales) = read_if_exists(&root.join(SCALES_FILE))? else {
        return Ok(ScalePage::default());
    };
    let scales = cost_model::parse_scales(&scales).map_err(|e| format!("{SCALES_FILE}: {e}"))?;
    let default = read(&root.join(DEFAULT_TRAFFIC_FILE))?;
    let default = cost_model::parse_default_traffic(&default)
        .map_err(|e| format!("{DEFAULT_TRAFFIC_FILE}: {e}"))?
        .traffic;
    let prices = price_files(root)?;
    let mut projects = Vec::new();
    for project in roots.iter().filter(|r| !r.contains('/')) {
        let (plane, phase) = plane_and_phase(root, project)?;
        projects.push(ProjectInput {
            project: project.clone(),
            plane,
            phase,
            traffic: traffic(root, project)?,
        });
    }
    Ok(build_scale(&projects, &default, &scales, &prices))
}

/// Every vendor's price file, by file name.
fn price_files(root: &Path) -> Result<Vec<PriceFile>, String> {
    let dir = root.join(PRICING_DIR);
    let mut names: Vec<String> = fs::read_dir(&dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| {
            Path::new(n).extension().is_some_and(|x| x == "toml")
                && !NOT_PRICES.contains(&n.as_str())
        })
        .collect();
    names.sort();
    names
        .iter()
        .map(|n| {
            cost_model::parse_price_file(&read(&dir.join(n))?)
                .map_err(|e| format!("{PRICING_DIR}/{n}: {e}"))
        })
        .collect()
}

/// A project's `plane` and `phase` from its `docs/project.toml`, each empty
/// when it doesn't say.
fn plane_and_phase(root: &Path, project: &str) -> Result<(String, String), String> {
    let rel = format!("{project}/docs/project.toml");
    let Some(text) = read_if_exists(&root.join(&rel))? else {
        return Ok((String::new(), String::new()));
    };
    let value: toml::Table = toml::from_str(&text).map_err(|e| format!("{rel}: {e}"))?;
    let field = |k: &str| {
        value
            .get(k)
            .and_then(toml::Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    Ok((field("plane"), field("phase")))
}

/// A project's `[traffic]` table, if its `docs/cost.toml` has one.
fn traffic(root: &Path, project: &str) -> Result<Option<Traffic>, String> {
    let rel = format!("{project}/{COST_FILE}");
    let Some(text) = read_if_exists(&root.join(&rel))? else {
        return Ok(None);
    };
    Ok(cost_model::parse_cost_file(&text)
        .map_err(|e| format!("{rel}: {e}"))?
        .traffic)
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn read_if_exists(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}
