//! Renders one component to HTML for the Rust tests, inside a router so its
//! links work.

use std::rc::Rc;

use dioxus::history::{History, MemoryHistory};
use dioxus::prelude::*;

#[derive(Clone, Routable, Debug, PartialEq)]
enum Page {
    #[route("/")]
    Shown {},
}

#[component]
fn Shown() -> Element {
    use_context::<fn() -> Element>()()
}

/// The HTML of `content`.
pub fn render(content: fn() -> Element) -> String {
    fn app() -> Element {
        rsx! { Router::<Page> {} }
    }
    let history: Rc<dyn History> = Rc::new(MemoryHistory::default());
    let mut dom = VirtualDom::new(app)
        .with_root_context(history)
        .with_root_context(content);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}
