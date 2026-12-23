//! Asking the curators' server, in the browser, who this is.

use crate::access::Access;

/// `GET /api/me` on the server at `origin` with the access `token` of the
/// signed-in user `sub`, called `name`.
pub async fn ask_server(origin: &str, token: &str, sub: &str, name: &str) -> Access {
    let response = reqwest::Client::new()
        .get(format!("{origin}/api/me"))
        .bearer_auth(token)
        .send()
        .await;
    match response {
        Ok(response) => {
            let status = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            Access::from_me(status, &body, sub, name)
        }
        Err(_) => Access::Unavailable(
            "The curators' server can't be reached. Check your connection.".into(),
        ),
    }
}
