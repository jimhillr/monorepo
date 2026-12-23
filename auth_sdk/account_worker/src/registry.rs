//! The products that take part, from the `PRODUCTS` var in
//! `wrangler.toml`. Adding a product is one change there: its entry and
//! its `[[services]]` binding.

use serde::Deserialize;

/// One product.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Product {
    /// Its name in this service's paths and records, such as `blue_eel`.
    /// Never change it: the records of who has erased what use it.
    pub name: String,
    /// The `[[services]]` binding to its Worker.
    pub binding: String,
    /// The Auth0 API its access tokens are for.
    pub audience: String,
    /// Its Auth0 client IDs, which its ID tokens are for.
    pub clients: Vec<String>,
}

/// Reads `PRODUCTS`, a JSON array.
///
/// # Errors
///
/// What is wrong with it. The service then does nothing at all, because a
/// product it can't see would keep somebody's data.
pub fn parse(products: &str) -> Result<Vec<Product>, String> {
    let products: Vec<Product> =
        serde_json::from_str(products).map_err(|e| format!("PRODUCTS: {e}"))?;
    for (i, product) in products.iter().enumerate() {
        let Product { name, binding, .. } = product;
        let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
        if name.is_empty() || !name.chars().all(plain) {
            return Err(format!("PRODUCTS: {name:?} is not a product name"));
        }
        if products[..i].iter().any(|p| p.name == *name) {
            return Err(format!("PRODUCTS: {name} is there twice"));
        }
        if binding.is_empty() || product.audience.is_empty() || product.clients.is_empty() {
            return Err(format!(
                "PRODUCTS: {name} needs a binding, an audience and a client"
            ));
        }
    }
    Ok(products)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EEL: &str = r#"{"name":"eel","binding":"EEL","audience":"https://eel","clients":["c"]}"#;

    #[test]
    fn products_are_read_and_mistakes_stop_everything() {
        assert_eq!(parse("[]"), Ok(Vec::new()));
        assert_eq!(parse(&format!("[{EEL}]")).map(|p| p.len()), Ok(1));
        for bad in [
            String::new(),
            format!("[{EEL},{EEL}]"),
            format!("[{}]", EEL.replace("\"eel\"", "\"../eel\"")),
            format!("[{}]", EEL.replace("[\"c\"]", "[]")),
            format!("[{}]", EEL.replace("binding", "bindings")),
        ] {
            assert!(parse(&bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_deployed_list_is_valid_and_every_product_is_bound() {
        let config = include_str!("../wrangler.toml");
        let list = config
            .lines()
            .find_map(|l| l.strip_prefix("PRODUCTS = '")?.strip_suffix('\''))
            .unwrap_or_default();
        for product in parse(list).unwrap_or_else(|e| panic!("{e}")) {
            let binding = format!("binding = \"{}\"", product.binding);
            assert!(config.contains(&binding), "{binding}");
        }
    }
}
