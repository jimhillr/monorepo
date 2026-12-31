//! Your account, and who Cued's facts come from.

use dioxus::prelude::*;

use crate::session::{Session, use_sign};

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
        Credits {}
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
