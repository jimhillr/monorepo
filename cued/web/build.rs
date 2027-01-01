//! Reads who Cued is from `docs/product.toml`, so its name and address are
//! written down in one place (standards/docs/product-identity.md).

use jimhillr_model::Product;

#[expect(
    clippy::disallowed_methods,
    reason = "a build script reads the product's own identity file"
)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    const FILE: &str = "../docs/product.toml";
    println!("cargo::rerun-if-changed={FILE}");
    let product = Product::parse(&std::fs::read_to_string(FILE)?)?;
    println!("cargo::rustc-env=CUED_NAME={}", product.name);
    // The API at sign-in that the Worker takes tokens for.
    println!(
        "cargo::rustc-env=CUED_AUDIENCE={}/api",
        product.site_origin()
    );
    // The Help page's guide (src/pages/help.rs).
    feedback_help::build::embed("../docs/user");
    Ok(())
}
