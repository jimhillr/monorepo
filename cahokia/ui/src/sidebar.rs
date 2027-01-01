use std::rc::Rc;

use dioxus::prelude::*;

const SIDEBAR_CSS: Asset = asset!(
    "/assets/styling/sidebar.css",
    AssetOptions::css().with_static_head(true)
);

/// The `id` of the panel, for the `aria-controls` of the button that opens it.
pub const SIDEBAR_ID: &str = "sidebar";

/// A panel that slides in from the right over the page.
///
/// Closed, nothing in it can be reached with the keyboard or is read out.
/// Opening it moves the keyboard focus into it; closing it, by any means,
/// Escape included, moves the focus back to `toggle`, the button that opens
/// it.
#[component]
pub fn Sidebar(
    /// Whether the panel is open. Escape sets it to `false`.
    is_open: Signal<bool>,
    /// What the panel is called when it is read out.
    label: String,
    /// The button that opens the panel, from its `onmounted`.
    toggle: ReadSignal<Option<Rc<MountedData>>>,
    children: Element,
) -> Element {
    let mut panel = use_signal(|| None::<Rc<MountedData>>);
    let mut was_open = use_signal(|| false);
    use_effect(move || {
        let open = is_open();
        // Leave the focus alone when the page first loads.
        if open == *was_open.peek() {
            return;
        }
        was_open.set(open);
        let target = if open { panel.peek() } else { toggle.peek() }.clone();
        spawn(async move {
            if let Some(element) = target
                && let Err(e) = element.set_focus(true).await
            {
                tracing::debug!("the menu could not move the focus: {e}");
            }
        });
    });

    rsx! {
        document::Link { rel: "stylesheet", href: SIDEBAR_CSS }

        aside {
            id: SIDEBAR_ID,
            class: if is_open() { "open" } else { "" },
            aria_label: label,
            tabindex: "-1",
            onmounted: move |evt| panel.set(Some(evt.data())),
            onkeydown: move |evt| {
                if evt.key() == Key::Escape {
                    is_open.set(false);
                }
            },
            div {
                class: "sidebar-content",
                {children}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[component]
    fn Harness(open: bool) -> Element {
        let is_open = use_signal(|| open);
        let toggle = use_signal(|| None);
        rsx! {
            Sidebar { is_open, label: "Controls", toggle, button { "Close" } }
        }
    }

    fn render(open: bool) -> String {
        dioxus_ssr::render_element(rsx! { Harness { open } })
    }

    #[test]
    fn it_is_a_labeled_panel_that_can_take_the_focus() {
        let html = render(true);
        assert!(
            html.contains("<aside id=\"sidebar\" class=\"open\""),
            "{html}"
        );
        assert!(html.contains("aria-label=\"Controls\""), "{html}");
        assert!(html.contains("tabindex=\"-1\""), "{html}");
        assert!(!render(false).contains("class=\"open\""));
    }

    /// Off-screen alone isn't enough: the keyboard still reached the closed
    /// panel's controls.
    #[test]
    fn closed_it_is_hidden_and_not_only_off_screen() {
        let css = include_str!("../assets/styling/sidebar.css");
        let rule = |selector: &str| {
            css.split_once(&format!("{selector} {{"))
                .and_then(|(_, rest)| rest.split_once('}'))
                .map(|(body, _)| body)
                .unwrap_or_default()
        };
        assert!(rule("#sidebar").contains("visibility: hidden;"));
        assert!(rule("#sidebar.open").contains("visibility: visible;"));
    }
}
