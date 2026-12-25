//! The form under the menu bar: the heading, the campaign buttons, the
//! date and time strip, the ten large buttons, the two links, the Compact
//! tick box, the "Backup Options" box, the "Registered To:" strip and the
//! status bar.

use std::rc::Rc;

use dioxus::prelude::*;

use super::Caption;
use crate::keys::Control;
use crate::layout::{self, BACKUP_OPTION_LIST, Rect, SCREEN_BUTTONS, Screen, color, tab};
use crate::window::MainWindow;

/// The form, laid out by the original's numbers.
#[component]
pub fn Form(
    /// What to show.
    window: MainWindow,
    /// The lines of the date and time strip.
    clock: Vec<String>,
    /// A button was pressed or a tick box clicked.
    on_press: EventHandler<Control>,
    /// The "<== Your Name ?" button was pressed.
    on_your_name: EventHandler<()>,
    /// One of the two links was clicked; this is where it goes.
    on_link: EventHandler<&'static str>,
    /// A control is on the screen.
    on_mounted: EventHandler<(Control, Rc<MountedData>)>,
    /// The keyboard moved to a control.
    on_focus: EventHandler<Control>,
) -> Element {
    let campaign_enabled = window.campaign_buttons_enabled();
    rsx! {
        main { class: "form",
            div {
                class: "heading-box",
                style: "{layout::HEADING_BOX.css()}background:{color::HEADING_BOX};",
            }
            h1 {
                class: "heading",
                style: "{layout::HEADING.css()}background:{color::HEADING_BOX};color:{color::HEADING_TEXT};font-weight:normal;",
                "{layout::HEADING_CAPTION}"
            }
            PushButton {
                control: Control::NextCampaign,
                caption: layout::NEXT_CAMPAIGN_CAPTION,
                tip: layout::CAMPAIGN_TIP,
                rect: layout::NEXT_CAMPAIGN,
                tab_stop: None,
                enabled: campaign_enabled,
                on_press,
                on_mounted,
                on_focus,
            }
            PushButton {
                control: Control::PreviousCampaign,
                caption: layout::PREVIOUS_CAMPAIGN_CAPTION,
                tip: layout::CAMPAIGN_TIP,
                rect: layout::PREVIOUS_CAMPAIGN,
                tab_stop: None,
                enabled: campaign_enabled,
                on_press,
                on_mounted,
                on_focus,
            }
            div {
                class: "strip clock",
                style: "{layout::CLOCK.css()}background:{color::CLOCK};",
                for (index , line) in clock.iter().enumerate() {
                    span { key: "{index}", "{line}" }
                }
            }
            for button in SCREEN_BUTTONS {
                PushButton {
                    key: "{button.tab_index}",
                    control: Control::Screen(button.screen),
                    caption: button.caption,
                    tip: button.tip,
                    rect: button.rect,
                    tab_stop: Some(button.tab_index),
                    enabled: window.screen_enabled(button.screen),
                    is_default: button.screen == Screen::Customers,
                    on_press,
                    on_mounted,
                    on_focus,
                }
            }
            Link {
                caption: layout::COMPANY_LINK_CAPTION,
                address: layout::COMPANY_LINK_ADDRESS,
                rect: layout::COMPANY_LINK,
                tab_index: tab::COMPANY_LINK,
                on_link,
            }
            Link {
                caption: layout::PRODUCTS_LINK_CAPTION,
                address: layout::PRODUCTS_LINK_ADDRESS,
                rect: layout::PRODUCTS_LINK,
                tab_index: tab::PRODUCTS_LINK,
                on_link,
            }
            TickBox {
                control: Control::CompactOnExit,
                caption: layout::COMPACT_ON_EXIT_CAPTION,
                rect: layout::COMPACT_ON_EXIT,
                tab_index: tab::COMPACT_ON_EXIT,
                ticked: window.compact_on_exit,
                on_press,
                on_mounted,
                on_focus,
            }
            fieldset {
                class: "group",
                style: "{layout::BACKUP_OPTIONS.css()}",
                legend { "{layout::BACKUP_OPTIONS_CAPTION}" }
                for option in BACKUP_OPTION_LIST {
                    label {
                        key: "{option.tab_index}",
                        class: "tick round",
                        style: "{option.rect.css_within(layout::BACKUP_OPTIONS)}",
                        input {
                            r#type: "radio",
                            name: "backup-options",
                            tabindex: "{option.tab_index}",
                            checked: window.backup == option.choice,
                            onchange: move |_| on_press.call(Control::Backup(option.choice)),
                            onmounted: move |event| {
                                on_mounted.call((Control::Backup(option.choice), event.data()));
                            },
                            onfocus: move |_| on_focus.call(Control::Backup(option.choice)),
                        }
                        span { "{option.caption}" }
                    }
                }
            }
            div {
                class: "strip registered",
                style: "{layout::REGISTERED_TO.css()}background:{color::REGISTERED_TO};",
                span { "{window.registered_to()}" }
            }
            if window.shows_your_name() {
                button {
                    class: "button your-name",
                    style: "{layout::YOUR_NAME.css()}background:{color::YOUR_NAME};",
                    tabindex: "{tab::YOUR_NAME}",
                    onclick: move |_| on_your_name.call(()),
                    "{layout::YOUR_NAME_CAPTION}"
                }
            }
            div {
                class: "status-bar",
                role: "status",
                style: "{layout::STATUS_BAR.css()}",
                "{window.status}"
            }
        }
    }
}

/// A raised button.
#[component]
fn PushButton(
    control: Control,
    caption: &'static str,
    tip: &'static str,
    rect: Rect,
    /// Its place in the tab order; `None` when the Tab key skips it.
    tab_stop: Option<u8>,
    enabled: bool,
    #[props(default)] is_default: bool,
    on_press: EventHandler<Control>,
    on_mounted: EventHandler<(Control, Rc<MountedData>)>,
    on_focus: EventHandler<Control>,
) -> Element {
    let tab_index = tab_stop.map_or_else(|| "-1".to_owned(), |index| index.to_string());
    rsx! {
        button {
            class: if is_default && enabled { "button default" } else { "button" },
            style: "{rect.css()}",
            title: "{layout::filled(tip)}",
            tabindex: "{tab_index}",
            disabled: !enabled,
            onclick: move |_| on_press.call(control),
            onmounted: move |event| on_mounted.call((control, event.data())),
            onfocus: move |_| on_focus.call(control),
            Caption { text: caption }
        }
    }
}

/// A tick box with its caption.
#[component]
fn TickBox(
    control: Control,
    caption: &'static str,
    rect: Rect,
    tab_index: u8,
    ticked: bool,
    on_press: EventHandler<Control>,
    on_mounted: EventHandler<(Control, Rc<MountedData>)>,
    on_focus: EventHandler<Control>,
) -> Element {
    rsx! {
        label { class: "tick", style: "{rect.css()}",
            input {
                r#type: "checkbox",
                tabindex: "{tab_index}",
                checked: ticked,
                onchange: move |_| on_press.call(control),
                onmounted: move |event| on_mounted.call((control, event.data())),
                onfocus: move |_| on_focus.call(control),
            }
            span {
                Caption { text: caption }
            }
        }
    }
}

/// One of the two links: blue, bold words that go to a web address.
#[component]
fn Link(
    caption: &'static str,
    address: &'static str,
    rect: Rect,
    tab_index: u8,
    on_link: EventHandler<&'static str>,
) -> Element {
    rsx! {
        button {
            class: "link",
            style: "{rect.css()}color:{color::LINK};",
            title: "{address}",
            tabindex: "{tab_index}",
            onclick: move |_| on_link.call(address),
            "{caption}"
        }
    }
}
