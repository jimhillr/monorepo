//! Reads who Cued is from `docs/product.toml`, so its address is written
//! down in one place (standards/docs/product-identity.md).

use jimhillr_model::Product;

#[expect(
    clippy::disallowed_methods,
    reason = "a build script reads the product's own identity file"
)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    const FILE: &str = "../docs/product.toml";
    println!("cargo::rerun-if-changed={FILE}");
    let product = Product::parse(&std::fs::read_to_string(FILE)?)?;
    // What the title sources are told we are. Wikimedia asks for an address
    // where they can reach whoever runs a client.
    println!(
        "cargo::rustc-env=CUED_CLIENT={}/{} ({})",
        product.name,
        std::env::var("CARGO_PKG_VERSION")?,
        product.site_origin()
    );
    // The API a token must be for. The app asks for the same one.
    println!(
        "cargo::rustc-env=CUED_AUDIENCE={}/api",
        product.site_origin()
    );
    Ok(())
}
