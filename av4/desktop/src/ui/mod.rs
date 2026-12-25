//! The main window, drawn with Dioxus in the style of the Windows
//! controls the original used. Every position, size, caption and tip
//! comes from the original form's own numbers ([`crate::layout`]) and
//! every menu entry from its menu table ([`crate::menus`]).
//!
//! These components only draw what they are given and report what was
//! pressed, so they render the same in a test as in the program.

mod caption;
mod form;
mod menu_bar;

use std::rc::Rc;

use dioxus::prelude::*;

use crate::keys::Control;
use crate::menus::Command;
use crate::window::MainWindow;

pub use caption::Caption;
pub use form::Form;
pub use menu_bar::MenuBar;

/// The stylesheet that gives the window its classic look.
pub const STYLESHEET: &str = include_str!("../../assets/classic.css");

/// The height of the menu bar in pixels. The original's menu bar sat
/// outside the form's own size; the stylesheet's `--menu-height` is the
/// same number.
pub const MENU_BAR_HEIGHT: u32 = 20;

/// The whole main window: the menu bar and the form under it.
#[component]
pub fn MainWindowView(
    /// What to show.
    window: MainWindow,
    /// The lines of the date and time strip.
    clock: Vec<String>,
    /// Which menu is open, by its place on the menu bar.
    open_menu: Option<usize>,
    /// A menu was opened (`Some`) or closed (`None`).
    #[props(default)]
    on_menu: EventHandler<Option<usize>>,
    /// A menu entry was chosen.
    #[props(default)]
    on_command: EventHandler<Command>,
    /// A button was pressed or a tick box clicked.
    #[props(default)]
    on_press: EventHandler<Control>,
    /// The "<== Your Name ?" button was pressed.
    #[props(default)]
    on_your_name: EventHandler<()>,
    /// One of the two links was clicked; this is where it goes.
    #[props(default)]
    on_link: EventHandler<&'static str>,
    /// A key went down anywhere in the window.
    #[props(default)]
    on_key: EventHandler<KeyboardEvent>,
    /// A control is on the screen and can be given the keyboard.
    #[props(default)]
    on_mounted: EventHandler<(Control, Rc<MountedData>)>,
    /// The keyboard moved to a control.
    #[props(default)]
    on_focus: EventHandler<Control>,
) -> Element {
    rsx! {
        div {
            class: "av4",
            tabindex: "-1",
            onkeydown: move |event| on_key.call(event),
            onclick: move |_| {
                if open_menu.is_some() {
                    on_menu.call(None);
                }
            },
            MenuBar {
                context: window.menu_context(),
                open_menu,
                on_menu,
                on_command,
            }
            Form {
                window,
                clock,
                on_press,
                on_your_name,
                on_link,
                on_mounted,
                on_focus,
            }
        }
    }
}
