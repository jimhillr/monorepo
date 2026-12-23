//! The products' Workers, over service bindings.

use auth_sdk_account::wire::{Applied, CHANGED_PATH, INTERNAL_HOST, Who};
use worker::{Env, Fetcher, Headers, Method, RequestInit};

use crate::registry::Product;
use crate::service::Products;

/// Every product and its binding.
pub struct Bound(Vec<(Product, Fetcher)>);

impl Bound {
    /// Binds each of `products`; one missing binding stops them all.
    pub fn open(env: &Env, products: Vec<Product>) -> Result<Self, String> {
        products
            .into_iter()
            .map(|product| match env.service(&product.binding) {
                Ok(service) => Ok((product, service)),
                Err(_) => Err(format!("no service binding for {}", product.name)),
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }

    pub fn find(&self, name: &str) -> Option<&Product> {
        self.0.iter().map(|(p, _)| p).find(|p| p.name == name)
    }
}

impl Products for Bound {
    fn names(&self) -> Vec<String> {
        self.0.iter().map(|(p, _)| p.name.clone()).collect()
    }

    async fn changed(&self, name: &str, sub: &str) -> Result<Applied, String> {
        let (_, service) = self
            .0
            .iter()
            .find(|(p, _)| p.name == name)
            .ok_or_else(|| format!("{name} is not bound"))?;
        let who = Who {
            sub: sub.to_owned(),
        };
        let applied = tell(service, &who).await;
        // A stuck product keeps an account from being erased, so say which.
        applied.map_err(|e| {
            worker::console_error!("account service: {name}: {e}");
            e
        })
    }
}

async fn tell(service: &Fetcher, who: &Who) -> Result<Applied, String> {
    let headers = Headers::new();
    headers
        .set("Content-Type", "application/json")
        .map_err(|e| e.to_string())?;
    let body = serde_json::to_string(who).map_err(|e| e.to_string())?;
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_headers(headers)
        .with_body(Some(body.into()));
    let url = format!("https://{INTERNAL_HOST}{CHANGED_PATH}");
    let mut response = service
        .fetch(url, Some(init))
        .await
        .map_err(|e| e.to_string())?;
    match response.status_code() {
        200 => response.json().await.map_err(|e| e.to_string()),
        status => Err(format!("answered {status}")),
    }
}
