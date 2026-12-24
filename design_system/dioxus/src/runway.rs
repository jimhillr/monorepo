//! The runway bar every app puts first inside its header (design_system
//! decision 0004 points 3 and 4, `docs/degradation.md`).
//!
//! ```ignore
//! use design_system_dioxus::{RunwayBar, Support, note_answer};
//!
//! rsx! {
//!     header { class: "ds-masthead",
//!         RunwayBar { app_on: RUNWAY_BAR, support: Support::new("Bear Down") }
//!         // the app's own header
//!     }
//! }
//!
//! // In the app's API client, after each answer:
//! note_answer(status, health_header.as_deref(), &error_body);
//! ```
//!
//! It shows to everyone only when the flag for every app and the app's own
//! (`app_on`) are both on, and as a `preview` to people the app's admin
//! chose ([`bar_shows`]). While hidden it draws and requests nothing.
//!
//! In the browser it reads `/health.json` from the app's own origin once,
//! with no cookies. It turns yellow or red at once when an answer passed to
//! [`note_answer`] says so. It makes no other request and stores nothing
//! (DEG-106).

use design_system_health::{
    BAR_CLASS, HealthReport, Live, MONEY_LABEL, SPONSOR_LABEL, Showing, bar_shows,
};
use dioxus::prelude::*;
use std::rc::Rc;

use crate::Support;

/// What the app's API or host last said, for this page view.
static LIVE: GlobalSignal<Option<Live>> = Signal::global(|| None);

/// Tells the bar about an answer the app got: its status, its
/// `x-jimhillr-health` header ([`design_system_health::HEALTH_HEADER`]) and,
/// for an error, its body. An answer that says nothing about health changes
/// nothing. An API on another origin must list the header in
/// `Access-Control-Expose-Headers`, or the browser hides it.
///
/// Call it from the app's components or tasks, where a Dioxus runtime is
/// running.
pub fn note_answer(status: u16, health: Option<&str>, body: &str) {
    let live = Live::from_answer(status, health, body);
    if live.is_some() && *LIVE.peek() != live {
        *LIVE.write() = live;
    }
}

/// The runway bar, or nothing while its flags are off. Put it first inside
/// the app's header.
///
/// `app_on` is the app's own flag, a constant in its code; `preview` is
/// whether this person was given the app's `runway_bar` flag. `report` is the health the
/// page starts with, if the build has one; without it the strip is neutral
/// until `/health.json` arrives.
///
/// `on_money` opens the money page inside the app, for an app whose router
/// has it: without it the link loads the page afresh, which loses anything
/// the app keeps only in memory, such as a sign-in. The explainer closes
/// first. A press with Ctrl, Cmd or Shift stays the browser's own.
///
/// Escape, a second press or **Close** closes the explainer. It opens on
/// its own only when the host's daily limit is hit, since parts of the page
/// then stop loading.
#[component]
pub fn RunwayBar(
    app_on: bool,
    #[props(default)] preview: bool,
    support: Support,
    #[props(default)] report: HealthReport,
    on_money: Option<EventHandler<()>>,
) -> Element {
    if !bar_shows(app_on, preview) {
        return rsx! {};
    }
    rsx! { Strip { support, report, on_money } }
}

/// The strip and the explainer it opens.
#[component]
fn Strip(support: Support, report: HealthReport, on_money: Option<EventHandler<()>>) -> Element {
    #[allow(unused_mut)] // only the browser sets it
    let mut report = use_signal(|| report);
    let mut open = use_signal(|| false);
    let mut strip = use_signal(|| None::<Rc<MountedData>>);

    #[cfg(target_arch = "wasm32")]
    use_future(move || async move {
        if let Some(read) = browser::health_file().await {
            report.set(read);
        }
    });

    let showing = use_memo(move || Showing::new(&report.read(), *LIVE.read()));
    use_effect(move || {
        if showing() == Showing::Paused {
            open.set(true);
        }
    });

    let focus_strip = move || {
        if let Some(strip) = strip.peek().clone() {
            spawn(async move {
                let _ = strip.set_focus(true).await;
            });
        }
    };
    let mut close = move || {
        open.set(false);
        focus_strip();
    };

    let app = &support.app;
    let name = showing().name(app);
    rsx! {
        div {
            class: BAR_CLASS,
            "data-level": showing().level().as_str(),
            onkeydown: move |event| {
                if event.key() == Key::Escape && open() {
                    event.stop_propagation();
                    close();
                }
            },
            button {
                r#type: "button",
                class: "ds-runway-bar",
                aria_label: "{name}",
                aria_expanded: "{open()}",
                title: "{name}",
                onmounted: move |event| strip.set(Some(event.data())),
                onclick: move |_| {
                    open.toggle();
                    // Safari doesn't focus a pressed button, and Escape
                    // needs the focus inside the bar.
                    focus_strip();
                },
                span { class: "ds-runway-label", {showing().label()} }
            }
            if open() {
                Explainer {
                    support,
                    showing: showing(),
                    on_close: move |()| close(),
                    on_money: on_money.map(|go| EventHandler::new(move |()| {
                        open.set(false);
                        go.call(());
                    })),
                }
            }
        }
    }
}

/// What the colour means today, that the app is free, and where the money
/// goes.
#[component]
fn Explainer(
    support: Support,
    showing: Showing,
    on_close: EventHandler<()>,
    on_money: Option<EventHandler<()>>,
) -> Element {
    let lead = showing.lead(&support.app);
    let promise = showing.promise(support.sponsor_url.is_some());
    rsx! {
        div { class: "ds-runway-note",
            p { role: "status", "{lead}" }
            if let Some(promise) = promise {
                p { {promise} }
            }
            ul { class: "ds-runway-links",
                li {
                    a {
                        href: "{support.ledger_url}",
                        onclick: move |event| {
                            // Ctrl, Cmd or Shift: a new tab or window.
                            if let Some(go) = on_money.filter(|_| event.modifiers().is_empty()) {
                                event.prevent_default();
                                go.call(());
                            }
                        },
                        {MONEY_LABEL}
                    }
                }
                if let Some(url) = &support.sponsor_url {
                    li { a { href: "{url}", rel: "noopener", {SPONSOR_LABEL} } }
                }
                li {
                    button {
                        r#type: "button",
                        class: "ds-runway-close",
                        onclick: move |_| on_close.call(()),
                        "Close"
                    }
                }
            }
        }
    }
}

/// Reading `/health.json` in the browser.
#[cfg(target_arch = "wasm32")]
mod browser {
    use design_system_health::{HEALTH_PATH, HealthReport};
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{RequestCredentials, RequestInit, Response};

    /// The app's own health file, the same for every visitor, asked for
    /// without cookies. `None` when it can't be read.
    pub async fn health_file() -> Option<HealthReport> {
        let init = RequestInit::new();
        init.set_credentials(RequestCredentials::Omit);
        let asked = web_sys::window()?.fetch_with_str_and_init(HEALTH_PATH, &init);
        let answer: Response = JsFuture::from(asked).await.ok()?.dyn_into().ok()?;
        if !answer.ok() {
            return None;
        }
        let text = JsFuture::from(answer.text().ok()?)
            .await
            .ok()?
            .as_string()?;
        let now = (js_sys::Date::now() / 1000.0) as i64;
        Some(HealthReport::parse(&text, now))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use design_system_health::{Cause, Level, MoneySignal};
    use design_system_pretend_device::{Screen, assert_has};

    /// Red for money, as every app is while its maker pays (decision 0004).
    fn red_for_money() -> HealthReport {
        HealthReport {
            level: Level::Critical,
            money: Some(MoneySignal {
                level: Level::Critical,
                ..MoneySignal::default()
            }),
            ..HealthReport::default()
        }
    }

    fn bar(report: HealthReport) -> Screen {
        let support = Support::new("Bear Down");
        let props = RunwayBarProps {
            app_on: false,
            preview: true,
            support,
            report,
            on_money: None,
        };
        Screen::new(RunwayBar, props, &[])
    }

    #[test]
    fn the_strip_says_the_level_in_words_and_starts_closed() {
        let screen = bar(red_for_money());
        screen.assert_role(
            "button",
            "Bear Down health: Paid for by its maker. What this means",
        );
        let html = screen.html();
        assert_has(
            &html,
            &[r#"data-level="critical""#, r#"aria-expanded="false""#],
        );
        assert!(!html.contains("ds-runway-note"), "{html}");
        assert!(screen.scripts().is_empty(), "stores and runs nothing");
    }

    #[test]
    fn an_app_whose_flag_is_off_draws_nothing() {
        let props = RunwayBarProps {
            app_on: false,
            preview: false,
            support: Support::new("Bear Down"),
            report: red_for_money(),
            on_money: None,
        };
        assert!(
            !Screen::new(RunwayBar, props, &[])
                .html()
                .contains("ds-runway")
        );
    }

    #[test]
    fn no_data_is_neutral() {
        let mut screen = bar(HealthReport::unknown());
        assert_has(&screen.html(), &[r#"data-level="unknown""#]);
        screen.click("Bear Down health");
        let html = screen.html();
        assert_has(&html, &["Bear Down is free and stays free.", "/money"]);
        assert!(!html.contains("ponsorship"), "{html}");
    }

    #[test]
    fn a_press_opens_it_and_a_second_press_escape_or_close_closes_it() {
        let mut screen = bar(red_for_money());
        let open = |s: &Screen| s.html().contains("ds-runway-note");
        screen.click("Bear Down health");
        assert!(open(&screen));
        assert_has(
            &screen.html(),
            &[
                r#"aria-expanded="true""#,
                "its maker pays the difference for now",
                "stays free",
            ],
        );
        screen.assert_role("link", "Where the money goes");
        assert!(!screen.has_role("link", "Sponsor"), "no portal yet");
        screen.click("Bear Down health");
        assert!(!open(&screen), "a second press");
        screen.click("Bear Down health");
        screen.press_key("Paid for by its maker", "a");
        assert!(open(&screen), "other keys leave it open");
        screen.press_key("Paid for by its maker", "Escape");
        assert!(!open(&screen), "Escape");
        screen.click("Bear Down health");
        screen.click("Close");
        assert!(!open(&screen), "Close");
    }

    /// The bar in an app whose router has the money page.
    #[component]
    fn WithRouter() -> Element {
        let mut page = use_signal(|| "practice");
        rsx! {
            RunwayBar { app_on: false, preview: true, support: Support::new("Bear Down"), on_money: move |()| page.set("money") }
            main { "On {page}" }
        }
    }

    #[test]
    fn an_app_can_open_its_money_page_itself() {
        let mut screen = Screen::new(WithRouter, (), &[]);
        screen.click("Bear Down health");
        assert_has(&screen.html(), &["On practice", r#"href="/money""#]);
        screen.click("Where the money goes");
        let html = screen.html();
        assert_has(&html, &["On money"]);
        assert!(!html.contains("ds-runway-note"), "closes first: {html}");
    }

    /// The bar with buttons that pass it an answer.
    #[component]
    fn WithApi() -> Element {
        rsx! {
            RunwayBar { app_on: false, preview: true, support: Support::new("Bear Down").with_sponsor(Some("https://sponsor.example.com/bear-down")) }
            button { onclick: move |_| note_answer(200, Some("critical"), ""), "shed" }
            button { onclick: move |_| note_answer(200, None, ""), "plain" }
            button { onclick: move |_| note_answer(200, Some("good"), ""), "well" }
            button { onclick: move |_| note_answer(429, None, "error code: 1027"), "cap" }
        }
    }

    #[test]
    fn an_api_answer_turns_it_red_and_back() {
        let mut screen = Screen::new(WithApi, (), &[]);
        assert_has(&screen.html(), &[r#"data-level="unknown""#]);
        screen.click("shed");
        screen.assert_role("button", "Bear Down health: May stop soon. What this means");
        screen.click("plain");
        assert_has(&screen.html(), &[r#"data-level="critical""#]);
        screen.click("well");
        assert_has(&screen.html(), &[r#"data-level="good""#]);
        assert!(!screen.html().contains("ds-runway-note"), "stays closed");
    }

    #[test]
    fn the_hosts_cap_error_opens_the_notice_once() {
        let mut screen = Screen::new(WithApi, (), &[]);
        screen.click("cap");
        let html = screen.html();
        assert_has(&html, &[r#"data-level="critical""#, "back at 00:00 UTC"]);
        screen.assert_role("link", "Sponsor");
        screen.click("Close");
        screen.click("cap");
        assert!(
            !screen.html().contains("ds-runway-note"),
            "closed stays closed"
        );
    }

    #[test]
    fn it_matches_the_html_for_pages_without_javascript() {
        let showing = Showing::Critical(Some(Cause::Money));
        let links = design_system_health::BarLinks {
            app: "Bear Down",
            money: crate::MONEY_PATH,
            sponsor: None,
        };
        let plain = design_system_health::bar_html(&links, showing);
        let mut screen = bar(red_for_money());
        screen.click("Bear Down health");
        let html = screen.html().replace("&#39;", "'");
        for class in [
            "ds-runway",
            "ds-runway-bar",
            "ds-runway-label",
            "ds-runway-note",
            "ds-runway-links",
        ] {
            let class = format!("class=\"{class}\"");
            assert!(plain.contains(&class) && html.contains(&class), "{class}");
        }
        for words in [showing.lead("Bear Down"), showing.name("Bear Down")] {
            assert!(plain.contains(&words) && html.contains(&words), "{words}");
        }
    }
}
