//! Your account: a copy of everything Cued keeps, deleting it, and who
//! Cued's facts come from.

use auth_sdk_access_ui::ui::DeleteAccount;
use dioxus::prelude::*;

use crate::api::{Api, Failed, use_api};
use crate::frame::APP;
use crate::session::{Session, use_sign};

/// Counts the times an account was deleted here, so the pages find out
/// again whose account is open (`frame::Personal`).
#[derive(Clone, Copy)]
pub struct Deleted(pub Signal<u32>);

#[component]
pub fn Account() -> Element {
    let sign = use_sign();
    let name = match &*sign.session.read() {
        Session::In { name, .. } => name.clone(),
        _ => String::new(),
    };
    rsx! {
        h1 { "Account" }
        p {
            "Signed in with your jimhillr account as "
            strong { "{name}" }
            "."
        }
        div { class: "cued-actions",
            button { class: "cued-button", onclick: move |_| sign.sign_out.call(()), "Sign out" }
        }
        section {
            h2 { "Your lists are private" }
            p {
                "Only you can see your watchlist and what you watched, and your partner while you share with one. "
                a { href: "/privacy", "What Cued keeps, and why" }
                "."
            }
        }
        section {
            h2 { "Download your data" }
            p { "A file with everything Cued keeps about you: your watchlist, what you watched and when, and what you share." }
            Download {}
        }
        Delete {}
        Credits {}
    }
}

/// The export, saved as a file. It needs no agreement and asks no title
/// source.
#[component]
fn Download() -> Element {
    let api = use_api();
    let mut said = use_signal(|| "");
    rsx! {
        div { class: "cued-actions",
            button {
                class: "cued-button",
                onclick: move |_| async move {
                    said.set("Getting it ready…");
                    said.set(match download(api).await {
                        Ok(()) => "Downloaded as cued-data.json.",
                        Err(Failed::SignedOut) => "Your sign-in has ended. Sign in again.",
                        Err(Failed::Said(_)) => "It couldn't be downloaded. Try again.",
                    });
                },
                "Download my data"
            }
        }
        p { class: "cued-quiet", role: "status", "{said}" }
    }
}

async fn download(api: Api) -> Result<(), Failed> {
    let text = api.text("/api/export").await?;
    save(&text).ok_or_else(|| Failed::Said("The browser didn't save it.".into()))
}

/// Has the browser save `text` as a file, from this page's own memory.
#[cfg(target_arch = "wasm32")]
fn save(text: &str) -> Option<()> {
    use wasm_bindgen::JsCast;
    let kind = web_sys::BlobPropertyBag::new();
    kind.set_type("application/json");
    let parts = js_sys::Array::of1(&text.into());
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &kind).ok()?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).ok()?;
    let link = web_sys::window()?.document()?.create_element("a").ok()?;
    let link = link.dyn_into::<web_sys::HtmlAnchorElement>().ok()?;
    link.set_href(&url);
    link.set_download("cued-data.json");
    link.click();
    web_sys::Url::revoke_object_url(&url).ok()
}

#[cfg(not(target_arch = "wasm32"))]
fn save(_text: &str) -> Option<()> {
    None
}

#[component]
fn Delete() -> Element {
    let sign = use_sign();
    let deleted = try_use_context::<Deleted>();
    let session = sign.session.read();
    let Some(sign_in) = session.sign_in() else {
        return rsx! {};
    };
    rsx! {
        section {
            h2 { "Delete your account" }
            p { "This deletes your one jimhillr account, for every jimhillr app, and what each app keeps for it." }
            DeleteAccount {
                app: APP,
                sign_in,
                on_sign_in_again: sign.sign_in_again,
                on_done: move |_| {
                    if let Some(Deleted(mut times)) = deleted {
                        times += 1;
                    }
                },
                p { "If you share with a partner, that ends now for both of you, and it doesn't come back if you keep your account." }
                p { "Want a copy first?" }
                Download {}
            }
        }
    }
}

/// CUED-016: the sources and their terms.
#[component]
fn Credits() -> Element {
    rsx! {
        section {
            h2 { "Where the facts come from" }
            p {
                "Shows and episodes come from "
                a { href: "https://www.tvmaze.com", rel: "noopener", "TVmaze" }
                ", under "
                a { href: "https://creativecommons.org/licenses/by-sa/4.0/", rel: "noopener", "CC BY-SA 4.0" }
                ". Movies and film series come from "
                a { href: "https://www.wikidata.org", rel: "noopener", "Wikidata" }
                ", which is in the public domain. If something is wrong there, anyone can correct it."
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::html;

    #[test]
    fn cued_016_the_account_page_credits_both_sources_and_their_terms() {
        let page = html(|| rsx! { Account {} });
        for url in [
            "https://www.tvmaze.com",
            "https://creativecommons.org/licenses/by-sa/4.0/",
            "https://www.wikidata.org",
        ] {
            assert!(page.contains(&format!(r#"href="{url}""#)), "{url}");
        }
    }
}
