use dioxus::prelude::*;

const NAVBAR_CSS: Asset = asset!(
    "/assets/styling/navbar.css",
    AssetOptions::css().with_static_head(true)
);

#[component]
pub fn Navbar(children: Element) -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: NAVBAR_CSS }

        div {
            id: "navbar",
            {children}
        }
    }
}
