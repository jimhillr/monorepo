//! A product's identity: `docs/product.toml` in its project
//! (`standards/docs/product-identity.md`, standards decision 0055 item 2).

use serde::Deserialize;

/// Where a project keeps its product's identity, from the project folder.
pub const PRODUCT_FILE: &str = "docs/product.toml";

/// The operator's own domain, where a product's mail may sit until the
/// product's own address works.
pub const OPERATOR_DOMAIN: &str = "jimhillr.com";

/// Who a product is to the people who use it: its name, where it lives, how
/// to write to it and how it looks.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Product {
    /// The name people see, such as `Blue Eel`.
    pub name: String,
    /// The host the site is served on, with no scheme or path.
    pub site_host: String,
    /// The host of the product's API Worker, when it has one.
    pub api_host: Option<String>,
    /// The domain the product's mail is sent from and received on.
    pub mail_domain: String,
    /// The product's `design_system` theme id.
    pub theme: String,
    /// The one line that names who runs the product.
    pub operator_line: String,
    /// The addresses people may write to.
    pub addresses: Addresses,
    /// Who the product's mail comes from, when it sends any.
    pub sender: Option<Sender>,
}

/// The public addresses, each only once mail to it is answered.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Addresses {
    /// Privacy questions and requests.
    pub privacy: String,
    /// Reports of a security hole.
    pub security: String,
    /// Help, when the product takes it by mail.
    pub help: Option<String>,
}

/// The From line of the product's mail.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sender {
    /// The name shown beside the address (EML-101).
    pub name: String,
    /// The address, on the product's `mail_domain`.
    pub address: String,
}

/// Whether `host` is a full lower-case DNS name, such as `a.example.com`.
fn is_host(host: &str) -> bool {
    let label_ok = |l: &str| {
        (1..=63).contains(&l.len())
            && !l.starts_with('-')
            && !l.ends_with('-')
            && l.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    host.len() <= 253 && host.contains('.') && host.split('.').all(label_ok)
}

/// The domain of a plain `local@domain` address, or `None` when it isn't one.
fn address_domain(address: &str) -> Option<&str> {
    let (local, domain) = address.split_once('@')?;
    let local_ok = !local.is_empty()
        && local
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-+._".contains(&b));
    (local_ok && is_host(domain)).then_some(domain)
}

impl Product {
    /// Reads and checks a `docs/product.toml`.
    ///
    /// # Errors
    ///
    /// Every problem in the file, one line each: not TOML, a missing or
    /// unknown field, empty text, a host that isn't one, or an address on a
    /// domain that is neither the product's nor the operator's.
    pub fn parse(text: &str) -> Result<Self, String> {
        let product: Self = toml::from_str(text).map_err(|e| e.to_string())?;
        let problems = product.problems();
        if problems.is_empty() {
            Ok(product)
        } else {
            Err(problems.join("\n"))
        }
    }

    /// The site's origin, such as `https://blue-eel.jimhillr.com`.
    #[must_use]
    pub fn site_origin(&self) -> String {
        format!("https://{}", self.site_host)
    }

    /// The API's origin, when the product has an API.
    #[must_use]
    pub fn api_origin(&self) -> Option<String> {
        self.api_host.as_ref().map(|host| format!("https://{host}"))
    }

    fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        let sender_name = self.sender.as_ref().map(|s| ("sender.name", &s.name));
        for (field, value) in [
            ("name", &self.name),
            ("theme", &self.theme),
            ("operator_line", &self.operator_line),
        ]
        .into_iter()
        .chain(sender_name)
        {
            if value.trim().is_empty() {
                out.push(format!("`{field}` is empty"));
            }
        }
        let api = self.api_host.as_ref().map(|h| ("api_host", h));
        for (field, host) in [
            ("site_host", &self.site_host),
            ("mail_domain", &self.mail_domain),
        ]
        .into_iter()
        .chain(api)
        {
            if !is_host(host) {
                out.push(format!(
                    "`{field}` is a host such as `app.example.com`, with no scheme or path, not `{host}`"
                ));
            }
        }
        let help = self.addresses.help.as_ref().map(|a| ("addresses.help", a));
        for (field, address) in [
            ("addresses.privacy", &self.addresses.privacy),
            ("addresses.security", &self.addresses.security),
        ]
        .into_iter()
        .chain(help)
        {
            let domain = address_domain(address);
            if domain != Some(&self.mail_domain) && domain != Some(OPERATOR_DOMAIN) {
                out.push(format!(
                    "`{field}` is an address on `{}` or `{OPERATOR_DOMAIN}`, not `{address}`",
                    self.mail_domain
                ));
            }
        }
        if let Some(sender) = &self.sender
            && address_domain(&sender.address) != Some(&self.mail_domain)
        {
            out.push(format!(
                "`sender.address` is an address on `{}`, not `{}`",
                self.mail_domain, sender.address
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"
name = "Otter"
site_host = "otter.example.com"
api_host = "api.otter.example.com"
mail_domain = "otter.example.com"
theme = "otter"
operator_line = "Otter is made by jimhillr."

[addresses]
privacy = "privacy@otter.example.com"
security = "security@jimhillr.com"

[sender]
name = "Otter"
address = "hello@otter.example.com"
"#;

    #[test]
    fn reads_a_product_and_its_origins() {
        let product = Product::parse(GOOD).unwrap();
        assert_eq!(product.name, "Otter");
        assert_eq!(product.site_origin(), "https://otter.example.com");
        assert_eq!(
            product.api_origin().as_deref(),
            Some("https://api.otter.example.com")
        );
        assert_eq!(product.addresses.help, None);
    }

    #[test]
    fn a_product_may_have_no_api_and_send_no_mail() {
        let text = GOOD
            .replace("api_host = \"api.otter.example.com\"\n", "")
            .split("[sender]")
            .next()
            .unwrap()
            .to_owned();
        let product = Product::parse(&text).unwrap();
        assert_eq!(product.api_origin(), None);
        assert_eq!(product.sender, None);
    }

    #[test]
    fn says_every_problem_at_once() {
        let text = GOOD
            .replace("name = \"Otter\"\nsite", "name = \" \"\nsite")
            .replace(
                "site_host = \"otter.example.com\"",
                "site_host = \"https://otter.example.com/\"",
            )
            .replace("privacy@otter.example.com", "jim@gmail.com")
            .replace("hello@otter.example.com", "hello@jimhillr.com");
        let err = Product::parse(&text).unwrap_err();
        for field in [
            "`name`",
            "`site_host`",
            "`addresses.privacy`",
            "`sender.address`",
        ] {
            assert!(err.contains(field), "{field} in {err}");
        }
        assert_eq!(err.lines().count(), 4, "{err}");
    }

    #[test]
    fn rejects_unknown_and_missing_fields() {
        assert!(Product::parse(&format!("nickname = \"x\"\n{GOOD}")).is_err());
        assert!(Product::parse(&GOOD.replace("theme = \"otter\"\n", "")).is_err());
    }

    #[test]
    fn hosts_and_addresses() {
        for bad in ["", "localhost", "A.com", "a..com", "-a.com", "a.com/x"] {
            assert!(!is_host(bad), "{bad}");
        }
        assert_eq!(address_domain("a+b@c.com"), Some("c.com"));
        for bad in ["@c.com", "a@", "a b@c.com", "a@b@c.com"] {
            assert_eq!(address_domain(bad), None, "{bad}");
        }
    }
}
