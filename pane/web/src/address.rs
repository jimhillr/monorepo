//! The filter in the address (pane decision 0007), so a link can open pane
//! already narrowed. The scope signal is what pane shows: the address sets
//! it once, when pane loads, and from then on every address pane goes to
//! and every link it shows carries it. The rules are
//! `pane_model::scope::Scope::{from_address, in_address}`.

use std::rc::Rc;
use std::sync::Arc;

use dioxus::history::{History, history, provide_history_context};
use dioxus::prelude::*;
use pane_model::scope::Scope;

use crate::route::Route;

/// The browser's history with the scope in every address, so the router
/// and its links agree on which page is open.
struct Scoped {
    browser: Rc<dyn History>,
    scope: Signal<Scope>,
}

impl History for Scoped {
    fn current_route(&self) -> String {
        self.scope.peek().in_address(&self.browser.current_route())
    }

    fn current_prefix(&self) -> Option<String> {
        self.browser.current_prefix()
    }

    fn can_go_back(&self) -> bool {
        self.browser.can_go_back()
    }

    fn go_back(&self) {
        self.browser.go_back();
    }

    fn can_go_forward(&self) -> bool {
        self.browser.can_go_forward()
    }

    fn go_forward(&self) {
        self.browser.go_forward();
    }

    fn push(&self, route: String) {
        self.browser.push(self.scope.peek().in_address(&route));
    }

    fn replace(&self, route: String) {
        self.browser.replace(self.scope.peek().in_address(&route));
    }

    fn external(&self, url: String) -> bool {
        self.browser.external(url)
    }

    fn updater(&self, callback: Arc<dyn Fn() + Send + Sync>) {
        self.browser.updater(callback);
    }

    fn include_prevent_default(&self) -> bool {
        self.browser.include_prevent_default()
    }
}

/// The scope pane opens with: the address's when it has one, which is not
/// stored, or else the stored one. Call it above the router, which then
/// keeps the scope in the address.
pub fn use_scope_from_address() -> Signal<Scope> {
    let scope = use_signal(|| {
        Scope::from_address(&history().current_route()).unwrap_or_else(crate::scope::load)
    });
    use_hook(|| {
        let browser = history();
        provide_history_context(Rc::new(Scoped { browser, scope }));
    });
    scope
}

/// Puts the scope in the open page's address when a press on the filter
/// bar changes it, and when Back opens an address from before the change.
/// It adds no entry to the browser's history and doesn't scroll.
pub fn use_scope_in_address(scope: Signal<Scope>) {
    use_effect(move || {
        // Reading both runs this again when either changes.
        let address = scope.read().in_address(&router().full_route_string());
        let Some(window) = web_sys::window() else {
            return;
        };
        if let Ok(browser) = window.history() {
            let state = browser.state().unwrap_or_default();
            // Refused only when the browser limits how often a page may do
            // this; the next change then puts it right.
            let _ = browser.replace_state_with_url(&state, "", Some(&address));
        }
    });
}

/// A link to another page of pane that carries the scope. Use it instead of
/// the router's own, whose address, copied or opened in a new tab, doesn't.
#[component]
pub fn Link(
    to: Route,
    class: Option<String>,
    active_class: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let to = crate::scope::use_scope().read().in_address(&to.to_string());
    rsx! {
        dioxus::prelude::Link {
            to: NavigationTarget::Internal(to),
            class,
            active_class,
            onclick: move |event| {
                if let Some(onclick) = onclick {
                    onclick.call(event);
                }
            },
            attributes,
            {children}
        }
    }
}
