use dioxus::prelude::*;

const HERO_CSS: Asset = asset!(
    "/assets/styling/hero.css",
    AssetOptions::css().with_static_head(true)
);
#[allow(dead_code)]
const HEADER_SVG: Asset = asset!("/assets/header.svg");

/// The home page banner. What the app passes as children, such as a link to
/// the family tree, goes under the words.
#[component]
pub fn Hero(#[props(default)] children: Element) -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: HERO_CSS }

        div {
            id: "hero",
            h1 {
                "Cahokia"
            }
            h2 {
                "Discover your ancestors!"
            }
            {children}
        }
    }
}
