//! Hand the crate its address and mail from `../docs/product.toml`, the one
//! place they are written (standards/docs/product-identity.md).

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = "../docs/product.toml";
    println!("cargo:rerun-if-changed={path}");
    let product: toml::Table = toml::from_str(&read(path)?)?;
    let host = product.get("site_host").and_then(toml::Value::as_str);
    let mail = product
        .get("addresses")
        .and_then(|a| a.get("privacy"))
        .and_then(toml::Value::as_str);
    println!(
        "cargo:rustc-env=PRODUCT_ORIGIN=https://{}",
        host.ok_or("no site_host")?
    );
    println!(
        "cargo:rustc-env=PRODUCT_MAIL={}",
        mail.ok_or("no privacy address")?
    );
    Ok(())
}

#[expect(clippy::disallowed_methods, reason = "reads docs/product.toml")]
fn read(path: &str) -> std::io::Result<String> {
    std::fs::read_to_string(path)
}
