//! The menu bar: File, Misc, Help and Register.

use dioxus::prelude::*;

use super::Caption;
use crate::menus::{Command, Context, Line, MENUS};

/// The menu bar, with the open menu's entries under its name.
#[component]
pub fn MenuBar(
    /// What the menus need to know to draw themselves.
    context: Context,
    /// Which menu is open.
    open_menu: Option<usize>,
    /// A menu was opened or closed.
    on_menu: EventHandler<Option<usize>>,
    /// An entry was chosen.
    on_command: EventHandler<Command>,
) -> Element {
    rsx! {
        nav { class: "menu-bar", role: "menubar",
            for (index , menu) in MENUS.iter().enumerate() {
                div {
                    key: "{index}",
                    class: if open_menu == Some(index) { "menu open" } else { "menu" },
                    button {
                        class: "menu-title",
                        role: "menuitem",
                        tabindex: "-1",
                        "aria-haspopup": "true",
                        "aria-expanded": if open_menu == Some(index) { "true" } else { "false" },
                        onclick: move |event| {
                            event.stop_propagation();
                            on_menu.call(if open_menu == Some(index) { None } else { Some(index) });
                        },
                        onmouseenter: move |_| {
                            if open_menu.is_some() && open_menu != Some(index) {
                                on_menu.call(Some(index));
                            }
                        },
                        Caption { text: menu.caption }
                    }
                    if open_menu == Some(index) {
                        ul { class: "menu-list", role: "menu",
                            for (row , line) in menu.lines(&context).into_iter().enumerate() {
                                MenuLine { key: "{row}", line, on_menu, on_command }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn MenuLine(
    line: Line,
    on_menu: EventHandler<Option<usize>>,
    on_command: EventHandler<Command>,
) -> Element {
    match line {
        Line::Separator => rsx! {
            li { class: "menu-separator", role: "separator" }
        },
        Line::Entry {
            caption,
            command,
            enabled,
            shortcut,
        } => rsx! {
            li { role: "none",
                button {
                    class: "menu-entry",
                    role: "menuitem",
                    tabindex: "-1",
                    disabled: !enabled,
                    onclick: move |event| {
                        event.stop_propagation();
                        on_menu.call(None);
                        on_command.call(command);
                    },
                    span {
                        if matches!(command, Command::OpenRecent(_)) {
                            "{caption}"
                        } else {
                            Caption { text: caption }
                        }
                    }
                    if let Some(shortcut) = shortcut {
                        span { class: "shortcut", "{shortcut}" }
                    }
                }
            }
        },
    }
}
