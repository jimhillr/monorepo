//! The project's other records that name the product's host: `docs/api.toml`
//! (its API's access) and `docs/public.toml` (its public listing). Their
//! readers need the host written there, so they must agree with
//! `docs/product.toml`.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use jimhillr_model::{PRODUCT_FILE, Product};
use toml::{Table, Value};

fn read(root: &Path, file: &str) -> Result<Option<Table>> {
    let path = root.join(file);
    if !path.exists() {
        return Ok(None);
    }
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    toml::from_str(&text)
        .map(Some)
        .with_context(|| format!("parsing {}", path.display()))
}

/// One message for each record that gives the product another address.
pub fn disagreements(root: &Path, project: &str, product: &Product) -> Result<Vec<String>> {
    let mut out = Vec::new();
    let api_file = format!("{project}/docs/api.toml");
    if let Some(api) = read(root, &api_file)? {
        let pairs = [
            ("host", product.api_host.as_deref(), "api_host"),
            ("site", Some(product.site_host.as_str()), "site_host"),
        ];
        for (key, want, field) in pairs {
            let has = api.get(key).and_then(Value::as_str);
            if has.is_some() && has != want {
                out.push(format!(
                    "{api_file} says `{key}` is {}, but `{field}` in {project}/{PRODUCT_FILE} is {}",
                    has.unwrap_or_default(),
                    want.unwrap_or("not set")
                ));
            }
        }
    }
    let public_file = format!("{project}/docs/public.toml");
    if let Some(public) = read(root, &public_file)? {
        let listings = public.get("listing").and_then(Value::as_array);
        for listing in listings.into_iter().flatten() {
            let text = |key| listing.get(key).and_then(Value::as_str);
            let Some(url) = text("url") else { continue };
            if text("name") == Some(&product.name)
                && url.trim_end_matches('/') != product.site_origin()
            {
                out.push(format!(
                    "{public_file} lists {} at {url}, but {project}/{PRODUCT_FILE} says {}",
                    product.name,
                    product.site_origin()
                ));
            }
        }
    }
    Ok(out)
}
