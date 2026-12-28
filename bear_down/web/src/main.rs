//! The bear_down web page: which NFL games a Bears fan, or a fan of any
//! team they pick, should root for this week. It fetches the team's guide
//! (`/rooting.json` for the Bears, `/teams/<team>.json` otherwise, written by
//! the `cli`), then the newer one from the odds API when there is one
//! (decision 0019, `odds.rs`), and ranks the week's games by their swing on
//! the selected goal (decisions 0002, 0007 and 0011).

mod accuracy;
mod clinch;
mod cries;
mod data;
mod feedback;
mod gameday;
use bear_down_core::Tier;
use bear_down_core::kickoff;
use bear_down_core::nav::keep_team;
use bear_down_core::words::costs_playoffs::TradeOff;
mod kept;
mod live;
mod live_odds;
mod live_poll;
mod live_socket;
mod odds;
mod pick_words;
mod picture;
mod ranking;
mod said_then;
mod schedule_words;
#[cfg(test)]
mod screens;
mod settled;
mod sitepass;
mod teams;
mod view;
mod visits;
mod watch;
mod watch_view;
mod week_ahead;
mod week_bar;
mod week_final;

use data::{
    ArchiveIndex, ArchiveWeek, Game, Goal, Rooting, no_pick_label, percent, pick_label,
    signed_percent, swing_for,
};
use design_system_dioxus::{
    Choice, ConsentProvider, ConsentPurpose, FooterLink, Icon, IconName, PrivacyChoices,
    SchemeToggle, SiteFooter, Stylesheets, Support, SupportNote, consent_given, set_theme,
    use_theme,
};
use dioxus::prelude::*;
use feedback::{
    ARM_ID_KEY, Arm, Assessment, CONSENT_HASH, EXPOSURE_PATH, exposure, exposure_key,
    takes_feedback, verdict,
};
use feedback_dioxus::{Asking, FeedbackForm};
use live_poll::Miss;
use pick_words::NoSide;
use view::Place;
use week_bar::{Span, WeekBar, Weeks};

/// The page's own styles, linked as a file so the CSP needs no
/// `'unsafe-inline'` styles. `dx bundle` also links it from `index.html`'s
/// head (static head), so the prerendered guide is styled at first paint;
/// `bear_down page` puts those links in the order the running app ends up
/// with, so the cascade is the same before and after it starts.
const STYLE: Asset = asset!("/src/style.css", AssetOptions::css().with_static_head(true));
/// The generated "bears" theme and its team variants (`design_system_cli render`),
/// in the head at first paint like [`STYLE`].
const THEME_CSS: Asset = asset!(
    "/design/theme.css",
    AssetOptions::css().with_static_head(true)
);

/// bear_down's own theme, the only one it shows.
fn bears() -> Option<(String, String)> {
    Some(("bears".into(), "Chicago Bears".into()))
}

/// The user guide, served on Bear Down's own origin as static HTML
/// (`bear_down page --site` writes `help.html`), which holds the Privacy
/// section until the app serves its own `/privacy` (design_system decision
/// 0001). Apps never link to the repository (forge decision 0009).
const GUIDE: &str = "/help";

/// Where every Privacy link goes: the guide's Privacy section until the
/// app serves the standard page at `/privacy` from `docs/privacy.toml`
/// (design_system decision 0001, point 9), then `/privacy`. It keeps the
/// fan's `team`, so the guide's menu leads back to it (decision 0021).
fn privacy_href(team: &str) -> String {
    keep_team(&format!("{GUIDE}#privacy"), Some(team))
}

/// What the page keeps and sends, for the consent banner.
const PRIVACY_MANIFEST: &str = include_str!("../../docs/privacy.toml");

/// The one line in the disagree form, where feedback is collected, before
/// its Privacy link. Everything else the page keeps or sends is in
/// `docs/privacy.toml` and on the Privacy page.
const PRIVACY_LINE: &str =
    "Feedback is sent only when you tap Send, with no id, and what you write stays private.";

/// Bear Down's sponsor page on its own sponsorship portal, once that
/// exists (cost/docs/plans/2026-12-sponsorship-portal.md, phase 3). `None`
/// for now: apps never link to GitHub, so the GitHub Sponsors link came
/// down (2026-12-06), and with no page the masthead shows no sponsor link,
/// the schedule no sponsor note and the footer says we don't take money
/// yet.
const SPONSOR_URL: Option<&str> = None;

/// How people can support Bear Down, for the footer note; its money page
/// keeps the fan's `team`.
fn support(team: &str) -> Support {
    let mut support = Support::new("Bear Down").with_sponsor(SPONSOR_URL);
    support.ledger_url = keep_team(&support.ledger_url, Some(team));
    support
}

/// The standard footer's links (Jim, 2026-12-05: "a more standard footer
/// with about, privacy etc.."), keeping the fan's `team` on our own pages.
fn footer_links(team: &str) -> Vec<FooterLink> {
    vec![
        FooterLink::about(),
        FooterLink::privacy(privacy_href(team)),
        FooterLink::help(keep_team(&format!("{GUIDE}#getting-help"), Some(team))),
    ]
}

/// The site's footer: About, Privacy and Help, the Support note and the
/// Privacy choices.
#[component]
fn Footer(team: String) -> Element {
    rsx! {
        SiteFooter { app: "Bear Down", links: footer_links(&team),
            SupportNote { support: support(&team) }
            details { class: "privacy-choices",
                summary { "Privacy choices" }
                PrivacyChoices {}
            }
        }
    }
}

/// The footer's Appearance picker is gone (Jim, 2026-12-05), so a theme or
/// accessible-mode choice saved from it could no longer be undone. Put
/// them back to the Bears theme and the device's contrast setting, keeping
/// the light/dark choice the header toggle still controls.
fn reset_retired_choices(choice: Signal<Option<Choice>>) {
    let Some(saved) = choice.peek().clone() else {
        return;
    };
    if saved.theme != "bears" || saved.a11y != "system" {
        set_theme(
            choice,
            Choice {
                theme: "bears".into(),
                a11y: "system".into(),
                ..saved
            },
        );
    }
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let choice = use_theme();
    use_hook(move || reset_retired_choices(choice));
    // Counted once per page load, unless the fan asks not to be (decision 0023).
    use_hook(visits::count);
    let team = use_signal(initial_team);
    let prefs = watch_view::Prefs {
        in_market: use_signal(watch::saved_in_market),
        view: use_signal(view::initial),
    };
    // The picked week, or `None` for the one being played (BEAR-025).
    let showing = use_signal(view::initial_week);
    use_hook(move || view::follow_history(prefs.view, showing, team));
    let place = (prefs.view)();
    // The picked team's colors (decision 0012) and rallying cry (decision 0014).
    use_effect(move || set_team_colors(&team()));
    // The build's copy at first paint, then the odds API's guide when its
    // key is newer (decision 0019 point 6, `odds.rs`), then any newer one a
    // final brings in while the page is open (`refresh_odds`).
    let copy = use_resource(move || load(team()));
    let api = use_resource(move || odds::open(team()));
    let refreshed = use_signal(|| None::<Rooting>);
    let rooting = use_memo(move || {
        odds::overlay(
            odds::choose(copy.read().as_ref(), api.read().as_ref()),
            refreshed.read().as_ref(),
        )
    });
    // The place the deploy wrote into the page for before the app runs
    // (`bear_down page`, WEB-201) stays, and hides the app (style.css),
    // until the app has its own guide, then goes in the same frame the
    // app's page appears, so nothing flashes blank or unstyled. How it
    // works needs the record instead, so `Accuracy` removes it.
    use_effect(move || {
        if rooting.read().is_some() && (prefs.view)() != Place::How {
            remove_prerender();
        }
    });
    // The goal tab the fan picked in the guide. It lives here, not in the
    // guide, so the week ahead follows it and it outlasts a trip to
    // another place in the menu (BEAR-018); `ranking.rs` keeps it over a
    // page load, such as coming back from the standings. A goal a guide doesn't offer
    // falls back to the Super Bowl there (`Rooting::offered`).
    let goal = use_signal(ranking::saved);
    // Live scores from the live Worker (BEAR-015), polled at the interval
    // the file names, or pushed when it offers that, only while the tab is
    // visible and the fan is online.
    let live_feed = use_signal(|| None::<live::Feed>);
    let clock = use_signal(js_sys::Date::now);
    use_future(move || poll_live(live_feed));
    use_future(move || tick_clock(live_feed, clock));
    use_future(move || refresh_odds(live_feed, team, rooting, refreshed));
    let archive = use_resource(|| load_weeks("/archive/index.json"));
    let ahead = use_resource(|| load_weeks("/ahead/index.json"));
    // The live guide's own week, once it is in (`None` inside in the
    // playoffs): it says which weeks are over and which are to come.
    let now_week = use_memo(move || {
        let shown = rooting.read();
        let guide = shown.as_ref()?.guide.as_ref().ok()?;
        Some(guide.archive_week())
    });
    // The picked week and where it is in the season. The week being played
    // is the live guide's, whatever the address says.
    let picked = use_memo(move || {
        let week = showing()?;
        let span = week_bar::span_of(week, now_week()?);
        (span != Span::Now).then_some((week, span))
    });
    // The title names the place and the picked week too, so tabs and history
    // differ (WEB-101).
    use_effect(move || {
        let place = (prefs.view)();
        set_title(&match picked().filter(|_| place != Place::How) {
            Some((week, _)) => cries::week_title(place, week, &team()),
            None => cries::place_title(place, &team()),
        });
    });
    // The picked team's guide for the picked week, unless it is the live one.
    let other = use_resource(move || async move {
        let (team, (week, span)) = (team(), picked()?);
        let path = if span == Span::Ahead {
            week.ahead_path(&team)
        } else {
            week.path(&team)
        };
        let guide = fetch_text(&path)
            .await
            .and_then(|text| Rooting::parse(&text));
        Some((week, team, guide))
    });
    let index = |list: &Resource<Result<ArchiveIndex, String>>| {
        list.read()
            .as_ref()
            .and_then(|index| index.as_ref().ok())
            .cloned()
    };
    // Every team's guides are there for the same weeks (decision 0011).
    let weeks = Weeks::new(
        now_week().flatten(),
        index(&archive).as_ref(),
        index(&ahead).as_ref(),
    );
    // The pages outside the app have the weeks the bar offers.
    let page_week = showing().filter(|week| weeks.offers(*week));
    // The picked week's guide, `None` while it loads.
    let chosen = picked().map(|(week, span)| {
        // Until the picked team's own guide for the week is in, it is
        // loading. A link can name a week the site doesn't have, such as
        // last season's.
        let list = if span == Span::Ahead {
            &ahead
        } else {
            &archive
        };
        let missing = matches!(&*list.read(), Some(Ok(index)) if !index.weeks.contains(&week));
        let guide = if missing {
            Some(Err("It isn't one of this season's weeks.".to_string()))
        } else {
            other
                .read()
                .as_ref()
                .and_then(Option::as_ref)
                .filter(|(loaded, whose, _)| *loaded == week && *whose == team())
                .map(|(_, _, guide)| guide.clone())
        };
        Chosen { week, span, guide }
    });
    let shown = rooting.read().clone();
    // In the footer, under what is already on screen, so nothing moves.
    let stale = shown
        .as_ref()
        .and_then(|s| s.stale_since.as_deref())
        .map(|at| odds::stale_note(at, js_sys::Date::now()))
        .or_else(|| {
            // Odds made on a live final nflverse doesn't have yet.
            shown
                .as_ref()
                .and_then(|s| s.guide.as_ref().ok())
                .and_then(odds::provisional_note)
        })
        // It is about the live guide.
        .filter(|_| chosen.is_none());
    let body = match shown.map(|s| s.guide) {
        // How it works needs no guide: it reads the record itself.
        _ if place == Place::How => rsx! { accuracy::Accuracy {} },
        None => rsx! { p { class: "status", "Loading this week's games…" } },
        Some(Err(e)) => rsx! {
            p { class: "status error", "Couldn't load this week's rooting guide. {e}" }
        },
        Some(Ok(live)) => {
            // Only the rooting guide has a footer for the note: elsewhere
            // it goes under the view.
            let below = stale.clone().filter(|_| place != Place::Picks);
            rsx! {
                PickedWeek { live, chosen, weeks, now: js_sys::Date::now(), arm: current_arm(), prefs, goal, live_feed, clock, showing, stale }
                if let Some(note) = below {
                    p { class: "status odds-stale", role: "status", "{note}" }
                }
            }
        }
    };
    rsx! {
        // Before the consent banner, so it is always Tab's first stop.
        SkipLink {}
        // Asks for experiments and measurement on a first visit, from
        // docs/privacy.toml (design_system decision 0001, point 5).
        ConsentProvider { manifest: PRIVACY_MANIFEST, policy_href: privacy_href(&team()),
        Stylesheets {
            default_theme: "bears",
            app_stylesheet: THEME_CSS.to_string(),
            custom: bears(),
        }
        document::Stylesheet { href: STYLE }
        header { class: "ds-masthead", onresize: keep_clear_of_masthead,
            div { class: "masthead-inner",
                // The team opens the row, where the crest was, and its star
                // sits with the scheme toggle (Jim, 2026-12-20).
                TeamPicker { team }
                Brand { team: team() }
                // The one menu, the same on every page (decision 0021): in
                // this row on a wide screen, a row of its own below that.
                view::SiteNav { view: prefs.view, team: team(), week: page_week }
                div { class: "masthead-actions",
                    TeamStar { team }
                    SchemeToggle { default_theme: "bears" }
                    if let Some(url) = SPONSOR_URL {
                        a {
                            class: "sponsor-link",
                            href: "{url}",
                            rel: "noopener",
                            title: "Bear Down is free. Sponsoring pays for the apps.",
                            aria_label: "Sponsor Bear Down",
                            Icon { name: IconName::Heart }
                            span { class: "sponsor-text", aria_hidden: "true", " Sponsor" }
                        }
                    }
                }
            }
        }
        main { id: CONTENT_ID, tabindex: "-1",
            {body}
            Footer { team: team() }
        }
        }
    }
}

/// The page's own content, where [`SkipLink`] goes.
const CONTENT_ID: &str = "content";

/// The first stop for Tab (WCAG 2.4.1): past the team picker and the menu,
/// to the page's content. Out of sight until it has focus (style.css). It
/// moves the focus itself, so the address gains no `#content`.
#[component]
fn SkipLink() -> Element {
    rsx! {
        a {
            class: "skip-link",
            href: "#{CONTENT_ID}",
            onclick: move |event: MouseEvent| {
                event.prevent_default();
                focus_content();
            },
            "Skip to content"
        }
    }
}

/// Keeps what the browser scrolls to, such as a control reached with
/// Shift+Tab, out from under the sticky masthead (WCAG 2.4.11). The bar
/// wraps with the width, the text size and the team's cry, so its height is
/// measured; style.css has a guess until then, and `/pages.js` does the same
/// on the static pages.
fn keep_clear_of_masthead(event: ResizeEvent) {
    let Ok(size) = event.get_border_box_size() else {
        return;
    };
    let style = window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
        .and_then(|root| js_sys::Reflect::get(&root, &"style".into()).ok());
    if let Some(style) = style {
        // 8px for the focus ring.
        let room = format!("{}px", size.height.ceil() + 8.0);
        let _ = js_sys::Reflect::set(&style, &"scrollPaddingTop".into(), &room.into());
    }
}

fn focus_content() {
    use wasm_bindgen::JsCast;

    let content = window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id(CONTENT_ID))
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok());
    if let Some(content) = content {
        let _ = content.focus();
    }
}

/// The page's heading: the picked team's rallying cry (decision 0014).
#[component]
fn Brand(team: String) -> Element {
    let cry = cries::words(&team);
    // A long cry gets a smaller size on a phone (style.css).
    let wordmark = if cry.chars().count() > 16 {
        "ds-display brand-wordmark brand-wordmark-long"
    } else {
        "ds-display brand-wordmark"
    };
    rsx! {
        h1 { class: "brand",
            span { class: "{wordmark}", "{cry}" }
        }
    }
}

/// Sets the tab's title, as `Dioxus.toml` does for the Bears (decision 0014).
/// Set straight on the document, like the colors, so it never needs a
/// script the CSP would refuse.
fn set_title(title: &str) {
    if let Some(document) = web_sys::window().and_then(|w| w.document()) {
        document.set_title(title);
    }
}

/// Shows `team`'s colors: sets `data-variant` on `<html>` to its variant of
/// the "bears" theme, or removes it for the Bears.
fn set_team_colors(team: &str) {
    let Some(html) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
    else {
        return;
    };
    let _ = match teams::variant(team) {
        Some(id) => html.set_attribute("data-variant", &id),
        None => html.remove_attribute("data-variant"),
    };
}

/// The team the page opens on: the one the address names, then the team the
/// fan starred, then the Bears. Picking a team is only browsing; a star opts
/// in to opening on it (Jim, 2026-12-05: "Lets make sure it always
/// defaults to bears", then "Put a star on a team and it will always load
/// that team"). The key an older page kept every pick under is cleared.
fn initial_team() -> String {
    if let Some(storage) = local_storage() {
        let _ = storage.remove_item(teams::OLD_STORAGE_KEY);
    }
    teams::opening(
        &view::pathname(),
        &view::search(),
        starred_team().as_deref(),
    )
    .to_string()
}

/// The team this browser starred, if any.
fn starred_team() -> Option<String> {
    local_storage()?.get_item(teams::STAR_KEY).ok().flatten()
}

/// Stars `team` (the page opens on it) or, with `None`, clears the star.
fn set_starred_team(team: Option<&str>) {
    let Some(storage) = local_storage() else {
        return;
    };
    let _ = match team {
        Some(team) => storage.set_item(teams::STAR_KEY, team),
        None => storage.remove_item(teams::STAR_KEY),
    };
}

/// "Your team": a picker of all 32 teams. Choosing one loads its guide and
/// puts it in the address, so the link opens on that team (decision 0011).
#[component]
fn TeamPicker(team: Signal<String>) -> Element {
    let selected = team();
    rsx! {
        label { class: "team-picker",
            // A phone shows "Team CHI"; the picker's name stays in full (style.css).
            span { class: "team-picker-word", aria_hidden: "true", "Team" }
            span { class: "team-monogram", aria_hidden: "true", "{selected}" }
            span { class: "team-picker-label", "Your team " }
            select {
                value: "{selected}",
                onchange: move |event| {
                    let Some(picked) = teams::known(&event.value()) else { return };
                    set_address(picked);
                    team.set(picked.to_string());
                },
                for abbr in teams::ALL {
                    option {
                        key: "{abbr}",
                        value: "{abbr}",
                        selected: selected == abbr,
                        "{teams::name(abbr)}"
                    }
                }
            }
        }
    }
}

/// The star for the team showing: it makes the page open on that team;
/// without one it opens on the Bears.
#[component]
fn TeamStar(team: Signal<String>) -> Element {
    let selected = team();
    let mut starred = use_signal(starred_team);
    let is_starred = starred().as_deref() == Some(selected.as_str());
    let nickname = teams::nickname(&selected);
    let (icon, star_label) = if is_starred {
        (
            IconName::StarFilled,
            format!("Stop opening on the {nickname}"),
        )
    } else {
        (IconName::Star, format!("Always open on the {nickname}"))
    };
    rsx! {
        button {
            r#type: "button",
            class: "team-star",
            aria_pressed: "{is_starred}",
            aria_label: "{star_label}",
            title: "{star_label}",
            onclick: move |_| {
                let team = team();
                let next = (!is_starred).then_some(team);
                set_starred_team(next.as_deref());
                starred.set(next);
            },
            Icon { name: icon }
        }
    }
}

/// Puts `team` in the address bar (`/teams/DET`, nothing for the Bears unless
/// a star would open another team) without reloading, keeping any other
/// query parameter such as `?arm=` and the picked week.
fn set_address(team: &str) {
    let Some(window) = window() else {
        return;
    };
    let search = view::search();
    let place = view::from_address(&view::pathname(), &search);
    let starred = starred_team();
    let address = view::address(
        &search,
        place,
        teams::to_name(team, starred.as_deref()),
        view::week_from_address(&search),
    );
    if let Ok(history) = window.history() {
        let _ = history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&address));
    }
}

/// A picked week that isn't the one being played.
#[derive(Clone, Debug, PartialEq)]
struct Chosen {
    week: ArchiveWeek,
    span: Span,
    /// The team's guide for it, `None` while it loads.
    guide: Option<Result<Rooting, String>>,
}

/// Picks, Schedule or Watch for the picked week, under the week bar.
#[component]
fn PickedWeek(
    /// The guide of the week being played.
    live: Rooting,
    /// Another week, when one is picked.
    chosen: Option<Chosen>,
    weeks: Weeks,
    /// When the app drew this, in ms since the epoch.
    now: f64,
    arm: Arm,
    prefs: watch_view::Prefs,
    goal: Signal<Goal>,
    live_feed: Signal<Option<live::Feed>>,
    clock: Signal<f64>,
    showing: Signal<Option<ArchiveWeek>>,
    /// Says how old the live guide is when the odds API couldn't be read.
    #[props(default)]
    stale: Option<String>,
) -> Element {
    let place = (prefs.view)();
    let span = chosen.as_ref().map_or(Span::Now, |chosen| chosen.span);
    let guide = match &chosen {
        None => Some(Ok(live.clone())),
        Some(chosen) => chosen.guide.clone(),
    };
    let status = match &guide {
        Some(Ok(guide)) => week_bar::status(&guide.clone().with_finals()),
        _ => String::new(),
    };
    let label = chosen
        .as_ref()
        .map(|chosen| chosen.week.label())
        .unwrap_or_default();
    let past = chosen
        .as_ref()
        .filter(|_| span == Span::Past && place == Place::Picks)
        .map(|chosen| chosen.week);
    let team = live.team.clone();
    let body = match guide {
        // The plan is for every game left, whatever the week.
        _ if place == Place::Watch => {
            let game = chosen.as_ref().and_then(|chosen| {
                let guide = chosen.guide.as_ref()?.as_ref().ok()?;
                watch_view::week_line(
                    guide,
                    chosen.week.week,
                    live.watch.as_ref(),
                    (prefs.in_market)(),
                )
            });
            rsx! {
                watch_view::WatchView { key: "{live.team}", prefs, watch: live.watch.clone(), team: live.team.clone(), game, sponsor: SPONSOR_URL.map(str::to_string) }
            }
        }
        None => rsx! { p { class: "status", "Loading {label}…" } },
        Some(Err(e)) => rsx! {
            p { class: "status error", "Couldn't load the guide for {label}. {e}" }
        },
        Some(Ok(r)) if place == Place::Schedule => {
            let key = format!("{}-{:?}", r.team, r.week);
            rsx! {
                week_ahead::WeekAhead { key: "{key}", goal: r.offered(goal()), rooting: r.with_finals(), span, line: arm.line(), now, live_feed, clock }
            }
        }
        Some(Ok(r)) => {
            // The live guide keeps its key when a new week begins, so the
            // fan's place on the page stays.
            let key = format!("{}-{}", r.team, label);
            rsx! {
                Guide { key: "{key}", rooting: r, span, arm, prefs, goal, live_feed, clock, stale }
            }
        }
    };
    rsx! {
        WeekBar { weeks, now_when: live.when(), status, picked: chosen.map(|chosen| chosen.week), showing }
        if let Some(week) = past {
            div { class: "archived", role: "note",
                said_then::ArchivedNote { week, team }
                button { class: "back", onclick: move |_| view::show_week(showing, None), "Back to this week" }
            }
        }
        {body}
    }
}

/// Fetches and parses `team`'s guide from the same origin.
async fn load(team: String) -> Result<Rooting, String> {
    Rooting::parse(&fetch_text(&teams::guide_path(&team)).await?)
}

/// Fetches and parses the list of weeks at `path`. Until the deploy builds
/// them there is none, and the week bar offers no such weeks.
async fn load_weeks(path: &str) -> Result<ArchiveIndex, String> {
    ArchiveIndex::parse(&fetch_text(path).await?)
}

/// Fetches a file from the same origin as text, skipping the browser cache
/// so a nightly rebuild shows at once.
async fn fetch_text(path: &str) -> Result<String, String> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;

    let js = |e: wasm_bindgen::JsValue| format!("{e:?}");
    let window = window().ok_or("no browser window")?;
    let init = web_sys::RequestInit::new();
    init.set_cache(web_sys::RequestCache::NoCache);
    let response: web_sys::Response = JsFuture::from(window.fetch_with_str_and_init(path, &init))
        .await
        .map_err(js)?
        .dyn_into()
        .map_err(js)?;
    if !response.ok() {
        return Err(format!("The server answered {}.", response.status()));
    }
    JsFuture::from(response.text().map_err(js)?)
        .await
        .map_err(js)?
        .as_string()
        .ok_or_else(|| format!("{path} is not text"))
}

/// An ask for live scores with no answer after this long says so. A check
/// that hangs takes 30 seconds to give up, and the page said nothing until the
/// second one had: over a minute, longer than a fan looks (2026-12-25).
const SLOW_ASK_MS: u32 = 8_000;

/// An ask with no answer after this long says that the scores are on their
/// way. Not at once: the app takes over the prerendered page with nothing
/// moving (WEB-201), and most answers are here by then.
const ASKING_MS: u32 = 2_000;

/// Whether the page has waited [`ASKING_MS`] for its first answer.
static LIVE_ASKING: GlobalSignal<bool> = Signal::global(|| false);

/// Why the last asks for live scores got none, for [`live::no_score`].
static LIVE_MISS: GlobalSignal<Option<String>> = Signal::global(|| None);

/// The line that says why no live score is here, while one of this week's
/// `games` is on by the clock ([`live::no_score`]).
pub(crate) fn no_score(games: &[Game], feed: Option<&live::Feed>, now: f64) -> Option<String> {
    let on: Vec<&str> = games
        .iter()
        .filter(|g| {
            kickoff::status(&g.gameday, g.gametime.as_deref(), now) == kickoff::Status::InProgress
        })
        .map(|g| g.id.as_str())
        .collect();
    let code = LIVE_MISS.read();
    if feed.is_none() && code.is_none() && !*LIVE_ASKING.read() {
        return None;
    }
    live::no_score(feed, code.as_deref(), &on, now)
}

/// Reads the live Worker's file forever: at once when the page opens, or, after
/// a reload, once the scores the tab kept ([`kept`]), which show meanwhile,
/// are due to be read again; then at the pace [`live_poll::Pace`] sets, or over a socket the file is pushed
/// on while it offers one ([`live_socket::Line`]). A hidden tab or an
/// offline browser reads nothing, and asks at once when it is back. A failed
/// read keeps the last file, which ages out by the trust rules.
async fn poll_live(mut feed: Signal<Option<live::Feed>>) {
    live_poll::listen();
    let mut pace = live_poll::Pace::default();
    let mut line = live_socket::Line::default();
    // Asks missed in a row. One alone says nothing: the next, a second or a
    // few later, may be answered.
    let mut missed = 0_u32;
    let mut show = move |f: live::Feed| {
        *LIVE_MISS.write() = None;
        kept::keep_scores(&f);
        feed.set(Some(f));
    };
    if let Some(last) = kept::scores() {
        let wait = last.wait_seconds(js_sys::Date::now());
        feed.set(Some(last.feed));
        pace = live_poll::Pace::resumed();
        live_poll::rest(wait).await;
    }
    loop {
        if live_poll::offline() {
            *LIVE_MISS.write() = Some("offline".to_string());
        }
        live_poll::until_seen().await;
        if line.due(js_sys::Date::now()) {
            let end = live_socket::watch(site_pass().await, &mut show).await;
            match line.after(end, js_sys::Date::now(), js_sys::Math::random()) {
                live_socket::Next::Ask => {}
                live_socket::Next::Wait(seconds) => live_poll::rest(seconds).await,
            }
            continue;
        }
        let slow = spawn(async {
            sleep_ms(ASKING_MS).await;
            if !*LIVE_ASKING.peek() {
                *LIVE_ASKING.write() = true;
            }
            sleep_ms(SLOW_ASK_MS - ASKING_MS).await;
            // What failed before says more than what is slow now.
            if LIVE_MISS.peek().is_none() {
                *LIVE_MISS.write() = Some(sitepass::waiting());
            }
        });
        let ask = fetch_live().await;
        slow.cancel();
        let ask = ask.map(|f| {
            let hint = f.next_poll_seconds();
            line.on_file(f.pushes(live_socket::trying()));
            show(f);
            hint
        });
        if let Err(miss) = &ask {
            kept::missed_scores();
            missed += 1;
            if missed > 1 || LIVE_MISS.peek().is_some() {
                *LIVE_MISS.write() = Some(miss.code().to_string());
            }
        } else {
            missed = 0;
        }
        let wait = pace.after(&ask);
        if ask.is_err() || !line.due(js_sys::Date::now()) {
            live_poll::rest(wait).await;
        }
    }
}

/// Moves the page's clock every 5 seconds while a game is on, so the
/// scores' age and the Delayed and taken-down rules keep up between
/// fetches.
async fn tick_clock(feed: Signal<Option<live::Feed>>, mut clock: Signal<f64>) {
    loop {
        sleep_ms(5000).await;
        if feed.read().as_ref().is_some_and(live::Feed::any_on) {
            clock.set(js_sys::Date::now());
        }
    }
}

/// Reads the odds API again while the page is open: a few minutes after a
/// game on the live feed goes final, then until the key changes, within
/// the page's read caps (`odds::Refresh`). A newer guide goes in
/// `refreshed`, which the page shows in place (`odds::overlay`); the guide
/// keeps its component key, so the fan's tab, goal and scroll stay. A
/// failed read says nothing: the guide on screen is still the latest the
/// page knows.
async fn refresh_odds(
    feed: Signal<Option<live::Feed>>,
    team: Signal<String>,
    shown: Memo<Option<odds::Shown>>,
    mut refreshed: Signal<Option<Rooting>>,
) {
    let mut plan = odds::Refresh::default();
    loop {
        sleep_ms(5000).await;
        let now = js_sys::Date::now();
        if let Some(f) = feed.peek().as_ref() {
            plan.on_feed(f, now);
        }
        if !plan.due(now) || !live_poll::seen() {
            continue;
        }
        let read = odds::fetch(team.peek().clone()).await;
        let on_screen = shown
            .peek()
            .as_ref()
            .and_then(|s| s.guide.as_ref().ok())
            .cloned();
        let found = match (read, on_screen) {
            (Ok(Some(r)), Some(now_shown)) if odds::newer(&now_shown, &r) => {
                refreshed.set(Some(r));
                true
            }
            _ => false,
        };
        plan.after_read(found, js_sys::Date::now());
    }
}

/// Reads the live scores. On the Bear Down site itself the page first gets
/// a site pass (Turnstile, `sitepass.rs`) and sends it; the Worker answers
/// nothing without one (cost decision 0005), so with no pass the cards keep
/// their kickoff times. A pass works only from the address that got it (cost
/// decision 0006), so when a fan's network changes the Worker answers 403:
/// the page then gets a new pass and reads again at once, so the scores keep
/// their pace. The same goes for a pass from the browser's storage that has
/// no calls left this minute ([`sitepass::replaces`]). Once only, so a pass that never works isn't asked for in a
/// loop. No cookies or credentials: nothing about the fan goes to
/// the live Worker.
async fn fetch_live() -> Result<live::Feed, Miss> {
    let pass = site_pass().await?;
    let read = read_live(live::LIVE_URL, pass.as_deref()).await;
    let (Err(miss), Some(used)) = (&read, &pass) else {
        return read;
    };
    if !sitepass::replaces(miss, used) {
        return read;
    }
    sitepass::forget(used);
    let fresh = sitepass::pass().await?;
    let again = read_live(live::LIVE_URL, Some(&fresh)).await;
    if matches!(again, Err(Miss::Refused)) {
        sitepass::forget(&fresh);
    }
    again
}

/// The site pass this page reads with, or none on a host that uses none
/// ([`live::uses_pass`]).
async fn site_pass() -> Result<Option<String>, Miss> {
    let host = web_sys::window()
        .and_then(|w| w.location().hostname().ok())
        .unwrap_or_default();
    if live::uses_pass(&host) {
        sitepass::pass().await.map(Some)
    } else {
        Ok(None)
    }
}

/// One read of the live scores at `url`, with the pass when there is one.
async fn read_live(url: &str, pass: Option<&str>) -> Result<live::Feed, Miss> {
    use wasm_bindgen::JsCast;

    sitepass::waits_for("scores");
    let js = |e: wasm_bindgen::JsValue| Miss::Other(sitepass::code("scores", &e));
    let window = web_sys::window().ok_or(Miss::Other("no browser window".into()))?;
    let init = web_sys::RequestInit::new();
    init.set_cache(web_sys::RequestCache::NoStore);
    init.set_mode(web_sys::RequestMode::Cors);
    init.set_credentials(web_sys::RequestCredentials::Omit);
    if let Some(pass) = pass {
        let headers = js_sys::Object::new();
        js_sys::Reflect::set(
            &headers,
            &"Authorization".into(),
            &format!("Bearer {pass}").into(),
        )
        .map_err(js)?;
        init.set_headers(&headers);
    }
    let response: web_sys::Response =
        sitepass::answered(window.fetch_with_str_and_init(url, &init))
            .await
            .map_err(js)?
            .dyn_into()
            .map_err(js)?;
    if pass.is_some() && response.status() == 403 {
        return Err(Miss::Refused);
    }
    if response.status() == 429 {
        return Err(Miss::SlowDown);
    }
    if !response.ok() {
        return Err(Miss::Other(format!("scores {}", response.status())));
    }
    let text = sitepass::answered(response.text().map_err(js)?)
        .await
        .map_err(js)?
        .as_string()
        .ok_or(Miss::Other("scores unreadable".into()))?;
    live::Feed::parse(&text).map_err(|_| Miss::Other("scores unreadable".into()))
}

/// Waits `ms` milliseconds on the browser's timer.
async fn sleep_ms(ms: u32) {
    let ms = i32::try_from(ms).unwrap_or(i32::MAX);
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        if let Some(window) = web_sys::window() {
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}

/// A week's guide. One that isn't being played (`span`) has no banner and no
/// live scores, takes no feedback and reports no exposures, since feedback
/// on other weeks would mix into the A/B test's results. Feedback and exposures
/// name the team
/// whose guide showed, so each team's results stay apart (decision 0011). The
/// NFC North goal is only for an NFC North team.
#[component]
fn Guide(
    rooting: Rooting,
    span: Span,
    prefs: watch_view::Prefs,
    /// The goal tab picked, shared with the week ahead (`App`).
    goal: Signal<Goal>,
    live_feed: Signal<Option<live::Feed>>,
    clock: Signal<f64>,
    /// This page load's A/B arm (`current_arm`), the same everywhere on the page.
    arm: Arm,
    /// Says how old the guide is when the odds API couldn't be read (`odds.rs`).
    #[props(default)]
    stale: Option<String>,
) -> Element {
    // A goal this guide doesn't offer, such as NFC North picked on the
    // Lions' guide and kept on the Bills', shows the Super Bowl instead.
    let goal_now = rooting.offered(goal());
    let nfc_north = rooting.nfc_north_team();
    let offered = rooting.goals();
    let nick = teams::nickname(&rooting.team).to_string();
    // The season's finals, read once a game is on: the playoff picture and
    // each game's "What if" seed (picture.rs).
    let results = picture::use_results(live_feed);
    let (playing, archived) = (span == Span::Now, span == Span::Past);
    // One exposure per arm, week and tab in each visit.
    let season = rooting.season;
    // The week feedback and exposures are for; none for another week. Every
    // team's guide takes feedback, each kept apart by its team.
    let week_now = rooting.week.filter(|_| playing);
    let team_now = rooting.team.clone();
    use_effect(move || {
        // The tab on screen, not one picked on a guide that offered more.
        let goal = goal();
        let goal = if offered.contains(&goal) {
            goal
        } else {
            Goal::default()
        };
        // Only with `measurement` consent, which Do Not Track and Global
        // Privacy Control count as refused (design_system decision 0001).
        let measured = consent_given(ConsentPurpose::Measurement, CONSENT_HASH);
        if let Some(week) = week_now.filter(|_| measured) {
            let key = exposure_key(&team_now, arm, season, week, goal);
            if mark_once(session_storage(), &key) {
                post(EXPOSURE_PATH, &exposure(&team_now, arm, season, week, goal));
            }
        }
    });
    let odds = &rooting.focus.odds;
    let goals = rooting.goals();
    let record = rooting.focus.record.display();
    let name = teams::name(&rooting.team).to_string();
    let purpose = match rooting.week.filter(|_| !playing) {
        Some(week) => bear_down_core::words::purpose_ahead(&nick, week),
        None => bear_down_core::words::purpose(&nick),
    };
    let ahead_note = rooting
        .week
        .filter(|_| span == Span::Ahead)
        .map(bear_down_core::words::week::ahead_note);
    let mut games = rooting.ranked(goal_now);
    let inside = (prefs.in_market)();
    let live_watch = rooting.watch.as_ref().filter(|_| !archived);
    // The page's clock: the time it loaded, moved on while a game is on.
    let now = clock();
    // Gameday hype, a recent win or the next game; none on another week.
    let header = playing.then(|| gameday::header(&rooting, now)).flatten();
    // Live scores only on the week being played.
    let feed = live_feed.read().clone().filter(|_| playing);
    let live_status = feed.as_ref().and_then(|f| f.status(now));
    let no_score = (playing && live_status.is_none())
        .then(|| no_score(&rooting.games, feed.as_ref(), now))
        .flatten();
    // The team's odds moved by the games on now: an estimate beside the
    // published odds, never in their place (the plan's estimate loop).
    let estimate = feed
        .as_ref()
        .filter(|_| !rooting.eliminated())
        .and_then(|f| live_odds::estimate(&rooting, f, now));
    // The games on now, each with its chance from the live score: each
    // moves up or down by what it can still change (live-games-by-stakes).
    let chances = feed
        .as_ref()
        .filter(|_| !rooting.eliminated())
        .map(|f| live_odds::chances(&rooting, f, now))
        .unwrap_or_default();
    let by_stake = live_odds::by_stake(&mut games, &chances, goal_now);
    // What the rules make certain goes before any estimate.
    rooting.rules_first(&mut games, goal_now);
    let counting = games.iter().any(|g| {
        let side = rooting.by_rules(&g.id, goal_now);
        side.is_some_and(clinch::Move::counts)
    });
    let scores: Vec<Option<live::Score>> = games
        .iter()
        .map(|g| match g.final_score {
            Some(score) => Some(past_final(g, score)),
            None => feed.as_ref().and_then(|f| f.score(&g.id, now)),
        })
        .collect();
    // The team's own game in the header, while it is on or just final.
    let own_score = rooting
        .games
        .iter()
        .find(|g| g.away == rooting.team || g.home == rooting.team)
        .and_then(|g| feed.as_ref().and_then(|f| f.score(&g.id, now)))
        .filter(|_| header.is_some());
    let no_games = games.is_empty();
    // The games that matter, then the rest folded into one closed line
    // each: those with no pick and those already played (decision 0021,
    // part 3). Each list ranks its own games.
    let no_side = |game: &Game| rooting.no_side(game, goal_now);
    let mut picks = Vec::new();
    let mut quiet = Vec::new();
    let mut played = Vec::new();
    for (game, score) in games.into_iter().zip(scores) {
        let list = match fold_of(game, goal_now, arm, !archived, now) {
            // A game that counts toward a magic number matters, however
            // little the simulated odds move.
            Fold::Quiet if rooting.by_rules(&game.id, goal_now).is_some() => &mut picks,
            // What is proven goes before the odds, both ways.
            Fold::Quiet if no_side(game) == Some(NoSide::CanMatter) => &mut picks,
            Fold::Pick if no_side(game) == Some(NoSide::CannotMatter) && !rooting.own(game) => {
                &mut quiet
            }
            Fold::Pick => &mut picks,
            Fold::Quiet => &mut quiet,
            Fold::Played => &mut played,
        };
        list.push((list.len() + 1, game, score));
    }
    let quiet_label = match (quiet.len(), goal_now) {
        (1, Goal::NfcNorth) => "1 game that doesn't matter to the NFC North".to_string(),
        (n, Goal::NfcNorth) => format!("{n} games that don't matter to the NFC North"),
        (1, _) => format!("1 game that doesn't matter to the {nick}"),
        (n, _) => format!("{n} games that don't matter to the {nick}"),
    };
    let played_label = match played.len() {
        1 => "1 game played".to_string(),
        n => format!("{n} games played"),
    };
    // Once every game left has been played, the played ones are the page,
    // so they open.
    let played_open = picks.is_empty();
    let row = |(rank, game, score): (usize, &Game, Option<live::Score>)| {
        let watch_on = live_watch.and_then(|watch| watch::guide_line(watch, &game.id, inside));
        // A game on now: what it can still change, and the odds with it
        // flipped (live-games-by-stakes).
        let stake = chances
            .iter()
            .find(|c| c.id == game.id)
            .map(|c| live_odds::stake(goal_now.swing(game), c.now))
            .filter(|s| *s > 0.0);
        let what_if = stake
            .and(feed.as_ref())
            .and_then(|f| live_odds::what_if(&rooting, f, now, &game.id));
        // Where the team would be seeded with it flipped: the regular season
        // only, like the playoff picture.
        let what_if_picture = what_if
            .as_ref()
            .filter(|_| rooting.round.is_none())
            .zip(feed.as_ref())
            .zip(results.read().as_ref())
            .and_then(|((flip, f), r)| {
                picture::what_if_line(
                    f,
                    r,
                    &rooting.team,
                    rooting.season,
                    now,
                    &game.id,
                    &flip.winner,
                )
            });
        rsx! {
            GameRow {
                key: "{goal_now.tab()}-{game.id}",
                rank,
                game: game.clone(),
                goal: goal_now,
                season: rooting.season,
                week: week_now,
                arm,
                team: rooting.team.clone(),
                live: !archived,
                now,
                score,
                stake,
                what_if,
                what_if_picture,
                nfc_north,
                watch_on,
                certain: rooting.by_rules(&game.id, goal_now).cloned(),
                no_side: no_side(game),
                own: rooting.own(game),
                prefs,
            }
        }
    };

    rsx! {
        div { class: "guide",
            // Beside the ranked games on a wide screen, above them on a phone.
            div { class: "guide-side",
                section { class: "ds-hero bears",
                    if let Some(header) = header {
                        div { class: "banner", role: "status",
                            p { class: "banner-headline", "{header.headline}" }
                            for line in &header.lines {
                                p { class: "banner-line", "{line}" }
                            }
                            if let Some(score) = &own_score {
                                p { class: "banner-live ds-num",
                                    "{score.line} · {score.detail}"
                                    if score.delayed {
                                        " · Delayed"
                                    }
                                }
                            }
                            if let Some(cry) = &header.cry {
                                p { class: "banner-cry", "{cry}" }
                            }
                        }
                    }
                    div { class: "hero-body",
                        div { class: "hero-head",
                            div {
                                h2 {
                                    "{name} "
                                    span { class: "ds-num record", "{record}" }
                                }
                                // What the page is for, unless there is nothing to pick.
                                if !archived && !no_games && !rooting.eliminated() {
                                    p { class: "purpose", {purpose} }
                                }
                            }
                        }
                        // What is certain first; the odds are estimates, so
                        // they wait behind one closed line (decision 0024).
                        if let Some(clinch) = rooting.clinch.clone() {
                            clinch::Certain { clinch }
                        }
                        details { class: "estimates",
                            summary { "{pick_words::ESTIMATES}" }
                            dl { class: "odds",
                                Stat { label: "Win the Super Bowl", value: percent(odds.champion) }
                                if !rooting.playoffs_clinched() {
                                    Stat { label: "Make the playoffs", value: percent(odds.playoffs) }
                                }
                                Stat { label: "Reach the divisional round", value: percent(odds.divisional_round) }
                                if nfc_north {
                                    Stat { label: "All four NFC North teams in the divisional round", value: percent(rooting.nfc_north_divisional) }
                                }
                            }
                        }
                        if let Some(estimate) = &estimate {
                            div { class: "live-odds", role: "status",
                                p { class: "ds-eyebrow live-odds-head", "Live estimate" }
                                dl { class: "odds live-odds-stats",
                                    Stat { label: "Win the Super Bowl", value: percent(estimate.champion) }
                                    if !rooting.playoffs_clinched() {
                                        Stat { label: "Make the playoffs", value: percent(estimate.playoffs) }
                                    }
                                    if nfc_north {
                                        Stat { label: "All four NFC North teams in the divisional round", value: percent(estimate.nfc_north_divisional) }
                                    }
                                }
                                p { class: "live-odds-note",
                                    "{estimate.note} The next full simulation replaces it, and it never changes a pick."
                                }
                            }
                        }
                    }
                }
                // The playoff picture if the scores hold, while games are on.
                if playing && rooting.round.is_none() {
                    picture::LivePicture { team: rooting.team.clone(), season: rooting.season, live_feed, clock, results }
                }

                // The schedule, watch plan, standings, injuries and stats
                // are in the menu (decision 0021), not linked from here.
                // Nothing to rank for a team that is out (settled.rs).
                if !rooting.eliminated() {
                    div { class: "games-head",
                        div { class: "ds-segmented toggle", role: "group", aria_label: "Rank games by",
                            button {
                                class: if goal_now == Goal::SuperBowl { "active" },
                                aria_pressed: goal_now == Goal::SuperBowl,
                                onclick: move |_| ranking::pick(goal, Goal::SuperBowl),
                                "{nick} Super Bowl"
                            }
                            if goals.contains(&Goal::Playoffs) {
                                button {
                                    class: if goal_now == Goal::Playoffs { "active" },
                                    aria_pressed: goal_now == Goal::Playoffs,
                                    onclick: move |_| ranking::pick(goal, Goal::Playoffs),
                                    // A phone shows "Playoffs"; its name stays in full (style.css).
                                    span { class: "goal-full", "Make the playoffs" }
                                    span { class: "goal-short", aria_hidden: "true", "Playoffs" }
                                }
                            }
                            if goals.contains(&Goal::NfcNorth) {
                                button {
                                    class: if goal_now == Goal::NfcNorth { "active" },
                                    aria_pressed: goal_now == Goal::NfcNorth,
                                    onclick: move |_| ranking::pick(goal, Goal::NfcNorth),
                                    "NFC North"
                                }
                            }
                        }
                    }
                    if let Some(note) = ahead_note {
                        p { class: "explain ahead-note", "{note}" }
                    }
                    p { class: "explain",
                        {pick_words::order(&goal_now.chances(&nick), counting)}
                        if by_stake {
                            " A game on now moves up or down by how much it can still change."
                        }
                    }
                }
            }
            // For moving by heading: the cards' own come under it.
            h2 { class: "sr-only", "The week's games" }
            section { class: "games",
                if rooting.eliminated() {
                    settled::Settled { rooting: rooting.clone(), live: !archived, now, score: own_score.clone(), prefs }
                } else if no_games {
                    p { class: "status", "No games this week." }
                } else {
                    if let Some(status) = live_status {
                        p { class: "live-status", role: "status",
                            if status.delayed {
                                span { class: "ds-pill delayed", "Delayed" }
                                " "
                            }
                            "{status.text}"
                        }
                    }
                    if let Some(why) = no_score {
                        p { class: "live-status", role: "status", "{why}" }
                    }
                    if !picks.is_empty() {
                        ol { class: "picks",
                            {picks.into_iter().map(&row)}
                        }
                    }
                    if !quiet.is_empty() {
                        details { class: "fold fold-quiet",
                            summary { "{quiet_label}" }
                            ol {
                                {quiet.into_iter().map(&row)}
                            }
                        }
                    }
                    if !played.is_empty() {
                        details { class: "fold fold-played", open: played_open,
                            summary { "{played_label}" }
                            ol {
                                {played.into_iter().map(&row)}
                            }
                        }
                    }
                }
            }

            // One line: when, then How it works. What it was computed from
            // sits behind the time (decision 0021, part 3).
            footer {
                div { class: "footer-line",
                    details { class: "footer-more",
                        summary {
                            if archived { "Rebuilt " } else { "Updated " }
                            "{kickoff::moment_label(&rooting.generated_at)}"
                        }
                        p { "From {rooting.simulations} simulated seasons." }
                        if let Some(g) = &rooting.latest_game {
                            p {
                                "Latest game included: {teams::nickname(&g.away)} {g.away_score} at {teams::nickname(&g.home)} {g.home_score} ({g.gameday})."
                            }
                        } else {
                            p { "No games of this season are included yet." }
                        }
                    }
                    a {
                        href: "{view::href(Place::How)}",
                        onclick: move |event: MouseEvent| {
                            event.prevent_default();
                            view::show(prefs.view, Place::How);
                        },
                        "How it works"
                    }
                }
                if let Some(note) = &stale {
                    p { class: "odds-stale", role: "status", "{note}" }
                }
            }
        }
    }
}

/// A past week's final score, on its game's card.
fn past_final(game: &Game, score: data::FinalScore) -> live::Score {
    use bear_down_core::words::schedule as words;

    live::Score {
        line: words::score_line(&game.away, score.away, &game.home, score.home),
        detail: words::FINAL.to_string(),
        on: false,
        delayed: false,
    }
}

/// Where a game's card goes on the guide.
#[derive(Clone, Copy, PartialEq)]
enum Fold {
    /// A pick: in the list, open.
    Pick,
    /// No pick for this goal: folded under "N games that don't matter".
    Quiet,
    /// Kicked off more than four hours ago: folded under "N games played".
    Played,
}

/// Which list `game` goes in, as its card decides (`GameRow`): played on
/// this week's guide once it is over, otherwise by whether this arm's line
/// makes it a pick.
fn fold_of(game: &Game, goal: Goal, arm: Arm, live: bool, now: f64) -> Fold {
    let status = if live {
        kickoff::status(&game.gameday, game.gametime.as_deref(), now)
    } else {
        kickoff::Status::Upcoming
    };
    if status == kickoff::Status::Played {
        Fold::Played
    } else if goal.verdict(game, arm.line()).0.is_some() {
        Fold::Pick
    } else {
        Fold::Quiet
    }
}

#[component]
fn Stat(label: &'static str, value: String) -> Element {
    rsx! {
        div { class: "stat",
            dt { "{label}" }
            dd { class: "ds-num ds-stat", "{value}" }
        }
    }
}

#[component]
fn GameRow(
    rank: usize,
    game: Game,
    goal: Goal,
    season: u16,
    week: Option<u8>,
    arm: Arm,
    /// The team whose guide this is.
    team: String,
    /// This week's guide, not a past week's: says whether a game has
    /// kicked off.
    live: bool,
    /// The page's clock, in ms since the epoch, which says whether it has.
    now: f64,
    /// The live score, quarter and clock, when the live Worker has a fresh
    /// one (BEAR-015).
    score: Option<live::Score>,
    /// For a game on now: how far the team's odds for `goal` are expected
    /// to move before the final whistle (`live_odds::stake`).
    #[props(default)]
    stake: Option<f64>,
    /// For a game on now: the team's odds with it flipped, behind the
    /// "What if" tap.
    #[props(default)]
    what_if: Option<live_odds::WhatIf>,
    /// For a game on now: where the team would be seeded with it flipped.
    #[props(default)]
    what_if_picture: Option<String>,
    /// Whether the guide's team is in the NFC North (shows that goal).
    #[props(default)]
    nfc_north: bool,
    /// For the team's own game: its channel and the service that shows it,
    /// for the fan's market (BEAR-013).
    watch_on: Option<String>,
    /// How the game counts toward a magic number (BEAR-024).
    #[props(default)]
    certain: Option<clinch::Move>,
    /// What the rules prove of a game they take no side in.
    #[props(default)]
    no_side: Option<NoSide>,
    /// Whether it is the guide's team's own game.
    #[props(default)]
    own: bool,
    prefs: watch_view::Prefs,
) -> Element {
    let s = goal.swing(&game);
    let when = kickoff::game_label(&game.id, &game.gameday, game.gametime.as_deref());
    let status = if live {
        kickoff::status(&game.gameday, game.gametime.as_deref(), now)
    } else {
        kickoff::Status::Upcoming
    };
    let away = teams::nickname(&game.away);
    let home = teams::nickname(&game.home);
    let nick = teams::nickname(&team).to_string();
    let matchup_label = format!("{away} at {home}");
    let no_side = no_side.filter(|_| status != kickoff::Status::Played);
    // A game that can't change the seed is no pick, whatever the odds say.
    // The team's own game keeps them: the page is about it.
    let settled = no_side == Some(NoSide::CannotMatter) && !own;
    let (root, tier) = if settled {
        (None, Tier::Negligible)
    } else {
        goal.verdict(&game, arm.line())
    };
    // The published explanation was written for the 0.05-point line; when
    // this arm's line turns the game into a pick, say why instead.
    // A pick whose direction didn't hold under every second opinion is a
    // lean (`docs/rooting-json.md`); the CLI already put the reason first in
    // a published pick's `why`.
    // What the rules say about a game makes the pick, and a firm one,
    // whatever the odds say (decision 0024). Only "clinches" and "out of
    // reach" are proven; the line's words keep the two apart.
    let certain = certain.filter(|_| status != kickoff::Status::Played);
    let lean = root
        .as_ref()
        .filter(|_| certain.is_none())
        .and_then(|_| s.lean());
    let why = match root.as_deref() {
        Some(team) if s.root_for.as_deref() != Some(team) => lean
            .clone()
            .into_iter()
            .chain([small_edge(team, s.swing, s.std_error, goal, arm)])
            .collect(),
        // This arm's line calls the game close where the published line said
        // it doesn't matter: only that first reason changes, and how the game
        // reaches the team still holds.
        None if tier == bear_down_core::Tier::Small && s.tier != tier.name() => {
            std::iter::once(too_close(s.swing, s.std_error, goal, arm))
                .chain(s.why.iter().skip(1).cloned())
                .collect()
        }
        _ => s.why.clone(),
    };
    let picked = match &certain {
        Some(help) => Some(help.root_for.clone()),
        None => root.clone(),
    };
    let mut why = why;
    if certain.is_some() {
        why.retain(|line| !pick_words::is_lean(line));
        if root.is_none() && !why.is_empty() {
            // The first reason only says the odds make no pick.
            why.remove(0);
        }
    }
    if settled {
        why.retain(|line| !pick_words::is_lean(line));
    }
    // The side the odds take when the rules take the other one.
    let overruled = root.clone().filter(|_| picked != root);
    // Why, in words: what the rules say, or the guide's first reason
    // without its numbers. The numbers are under "Why it matters".
    let reason = picked
        .as_deref()
        .filter(|_| certain.is_none() && status != kickoff::Status::Played)
        .map(|team| {
            let (reason, used) = pick_words::reason(&why, team, &goal.whom(&nick));
            if let Some(at) = used {
                why.remove(at);
            }
            reason
        });
    let pick = picked
        .as_deref()
        .map(|team| pick_label(teams::name(team), lean.is_some()));
    // Offered whatever Do Not Track or Global Privacy Control say: nothing
    // is sent until the fan writes a reason and taps Send.
    let shown = match &pick {
        Some(label) => label.clone(),
        None if no_side == Some(NoSide::CanMatter) => pick_words::CAN_MATTER.to_string(),
        None => no_pick_label(tier).to_string(),
    };
    let proven = certain.as_ref().and_then(|side| side.proven.clone());
    let no_side_line = no_side.and_then(|no_side| match no_side {
        NoSide::CannotMatter => Some(pick_words::cannot_matter(&team)),
        // Under a pick of the odds the reason is theirs.
        NoSide::CanMatter => pick.is_none().then(|| pick_words::can_matter(&team)),
    });
    let assessment = week.map(|_| Assessment {
        team: team.clone(),
        arm: arm.name().to_string(),
        goal,
        game: game.id.clone(),
        verdict: verdict(picked.as_deref(), tier),
    });
    // The swings are signed for the team picked: where the goals disagree the
    // Super Bowl pick costs playoff odds, and where the rules overrule the
    // odds it costs both. Playoff odds are larger and easier to feel, so the
    // Super Bowl view gives their swing too (decision 0002).
    let swung = picked
        .as_deref()
        .filter(|_| root.is_some() && status != kickoff::Status::Played);
    let impact = swung.map(|team| {
        let gain = swing_for(team, &game.home, s.swing);
        format!("{} {}", signed_percent(gain), goal.odds_label())
    });
    let playoffs = swung
        .filter(|_| goal == Goal::SuperBowl && game.playoffs.root_for.is_some())
        .map(|team| {
            let gain = swing_for(team, &game.home, game.playoffs.swing);
            format!("{} playoff odds", signed_percent(gain))
        });
    // Where the goals disagree, the card says so and the numbers say why the
    // pick stands. A pick of the rules stands on them.
    let trade_off =
        (goal == Goal::SuperBowl && overruled.is_none() && status != kickoff::Status::Played)
            .then(|| {
                TradeOff {
                    team: &team,
                    home: &game.home,
                    away: &game.away,
                    champion_pick: root.as_deref(),
                    small: tier == Tier::Small,
                    playoff_pick: game.playoffs.root_for.as_deref(),
                    playoffs_if_home_wins: game.playoffs.if_home_wins,
                    playoffs_if_away_wins: game.playoffs.if_away_wins,
                }
                .line()
            })
            .flatten();
    let played = status == kickoff::Status::Played;
    let card_class = match (pick.is_some() && !played, rank <= 2) {
        _ if played => "game played",
        (false, _) => "game neutral",
        (true, true) => "game top-pick",
        (true, false) => "game",
    };
    rsx! {
        li { class: "{card_class}", "data-game": "{game.id}",
            div { class: "game-main",
                div { class: "matchup",
                    div { class: "teams",
                        span { class: "ds-num ds-eyebrow rank-badge", "#{rank}" }
                        h3 { class: "game-name", "{away} at {home}" }
                        if score.is_none() && status == kickoff::Status::InProgress {
                            span { class: "ds-pill live", "In progress" }
                        }
                    }
                    if let Some(score) = &score {
                        span { class: if score.on { "ds-num live-score on" } else { "ds-num live-score" },
                            "{score.line} · {score.detail}"
                            if score.delayed {
                                " "
                                span { class: "ds-pill delayed", "Delayed" }
                            }
                        }
                    }
                    span { class: "ds-num meta", "{when}" }
                    if let Some(stake) = stake {
                        span { class: "ds-num meta at-stake", "{percent(stake)} {goal.odds_label()} still at stake" }
                    }
                    if let Some(line) = watch_on {
                        span { class: "watch-on",
                            "Watch: {line} · "
                            watch_view::WatchLink { prefs, text: "Watch plan".to_string() }
                        }
                    }
                }
                div { class: "pick",
                    match pick.filter(|_| !played) {
                        Some(label) => rsx! {
                            span { class: if lean.is_some() { "ds-pill root lean" } else { "ds-pill root" }, "data-tone": "accent", "{label}" }
                        },
                        None if played => rsx! { span { class: "ds-pill root", "Played, updating soon" } },
                        None => rsx! { span { class: "ds-pill root", "{shown}" } },
                    }
                }
            }
            if let Some(help) = certain {
                p { class: "certain", "{help.line}" }
                for note in [help.depends, help.note].into_iter().flatten() {
                    p { class: "certain-note", "{note}" }
                }
            }
            if let Some(line) = no_side_line {
                p { class: "certain-note", "{line}" }
            }
            if let Some(line) = reason {
                p { class: "reason", "{line}" }
            }
            if trade_off.is_some() {
                p { class: "trade-off", {pick_words::trade_off(&team)} }
            }
            // The team's odds with this game going the other way, behind one
            // tap (live-games-by-stakes). An estimate, like the live odds.
            if let Some(flip) = what_if {
                details { class: "what-if",
                    summary { "What if the {teams::nickname(&flip.winner)} win?" }
                    dl { class: "odds what-if-stats",
                        Stat { label: "Win the Super Bowl", value: percent(flip.estimate.champion) }
                        Stat { label: "Make the playoffs", value: percent(flip.estimate.playoffs) }
                        if nfc_north {
                            Stat { label: "All four NFC North teams in the divisional round", value: percent(flip.estimate.nfc_north_divisional) }
                        }
                    }
                    if let Some(line) = what_if_picture {
                        p { class: "what-if-picture", "{line}" }
                    }
                    p { class: "what-if-note", "{flip.estimate.note} An estimate; it never changes a pick." }
                }
            }
            // The numbers, why, and "Disagree? Tell us why", open from one
            // row, closed at first so a card is the matchup, when, the pick
            // and its reason (decisions 0021, part 3, and 0024, point 5).
            details { class: "why-disclosure",
                summary { {pick_words::why_summary(why.len())} }
                if let Some(theirs) = overruled {
                    p { class: "overruled", {pick_words::rules_first(&theirs)} }
                }
                if let Some(line) = proven {
                    p { class: "proven", "{line}" }
                }
                if let Some(impact) = impact {
                    p { class: "ds-num numbers",
                        span { class: "impact", "{impact}" }
                        if let Some(p) = playoffs {
                            " · "
                            span { class: "impact secondary", "{p}" }
                        }
                    }
                }
                if let Some(line) = trade_off {
                    p { class: "trade-off-odds", "{line}" }
                }
                if !why.is_empty() {
                    ul { class: "why",
                        for reason in why.iter() {
                            li { "{reason}" }
                        }
                    }
                }
                if let Some(assessment) = assessment {
                    DisagreeBox { assessment, matchup: matchup_label, shown }
                }
            }
        }
    }
}

/// The explanation for a pick that only this arm's lower line makes, in
/// the CLI's words ("A small edge: an Eagles win is better by 0.029 give or
/// take 0.010 Super Bowl points").
fn small_edge(team: &str, swing: f64, std_error: Option<f64>, goal: Goal, arm: Arm) -> String {
    let name = teams::nickname(team);
    let article = if name.starts_with(['A', 'E', 'I', 'O', 'U']) {
        "an"
    } else {
        "a"
    };
    format!(
        "A small edge: {article} {name} win is better by {}, over this page's {}-point line.",
        points_with_noise(swing, std_error, goal),
        arm.line_label(),
    )
}

/// The explanation for a game that only this arm's lower line calls too
/// close, in place of the published "Doesn't matter" ("Too close to call:
/// the difference is 0.020 give or take 0.012 Super Bowl points, near this
/// page's 0.02-point line").
fn too_close(swing: f64, std_error: Option<f64>, goal: Goal, arm: Arm) -> String {
    format!(
        "Too close to call: the difference is {}, near this page's {}-point line.",
        points_with_noise(swing, std_error, goal),
        arm.line_label(),
    )
}

/// A swing's size and noise ("0.029 give or take 0.010 Super Bowl points").
fn points_with_noise(swing: f64, std_error: Option<f64>, goal: Goal) -> String {
    let points = |p: f64| percent(p).trim_end_matches('%').to_string();
    let noise = std_error
        .map(|se| format!(" give or take {}", points(se)))
        .unwrap_or_default();
    let unit = match goal {
        Goal::Playoffs => "playoff",
        Goal::SuperBowl | Goal::NfcNorth => "Super Bowl",
    };
    format!("{}{noise} {unit} points", points(swing.abs()))
}

thread_local! {
    /// The arm picked for this page load, so every part of the page shows
    /// the same one.
    static ARM: std::cell::OnceCell<Arm> = const { std::cell::OnceCell::new() };
}

/// This browser's A/B arm: `?arm=a` or `?arm=b` if given. Otherwise, with
/// `experiment` consent, from a random id kept in `localStorage`, so the
/// browser stays in one arm all season. A fan who said no, or hasn't
/// answered, isn't in the experiment: always arm A, the published line, and
/// nothing is stored (design_system decision 0001). A kept id is deleted
/// once consent is gone.
fn current_arm() -> Arm {
    ARM.with(|arm| *arm.get_or_init(pick_arm))
}

fn pick_arm() -> Arm {
    let search = web_sys::window()
        .and_then(|window| window.location().search().ok())
        .unwrap_or_default();
    if let Some(arm) = Arm::from_query(&search) {
        return arm;
    }
    let storage = local_storage();
    if !consent_given(ConsentPurpose::Experiment, CONSENT_HASH) {
        if let Some(storage) = storage {
            let _ = storage.remove_item(ARM_ID_KEY);
        }
        return Arm::default();
    }
    // Without storage there is nowhere to keep an id, so no steady arm.
    let Some(storage) = storage else {
        return Arm::default();
    };
    let id = match storage.get_item(ARM_ID_KEY).ok().flatten() {
        Some(id) => id,
        None => {
            let id = format!("{:013x}", (js_sys::Math::random() * 2f64.powi(52)) as u64);
            let _ = storage.set_item(ARM_ID_KEY, &id);
            id
        }
    };
    Arm::for_id(&id)
}

/// The disagree form's words, kept together so the i18n pilot can move them
/// into `en-US` Fluent messages as they are
/// (`bear_down/issues/i18n-pilot-strings-in-fluent.md`). The button was "I
/// disagree with your assessment and would like to say why" until Jim
/// asked for a shorter one (2026-12-08); the form's prompt keeps the ask.
mod disagree_text {
    pub const BUTTON: &str = "Disagree? Tell us why";
    pub const TITLE: &str = "Tell us why";
    pub const INTRO: &str = "Send sends only what is under \u{201c}What Send sends\u{201d}: the game, what we said about it, the team and ranking you are on, which version of the page you see (A or B), and what you write.";
    pub const PROMPT: &str = "Why? What did we get wrong?";
    pub const ELSEWHERE: &str = "This older address can't take feedback.";
    pub const ELSEWHERE_LINK: &str = "Open Bear Down at its own address to tell us why";
}

/// "Disagree? Tell us why" (BEAR-010, Jim 2026-12-05). The button opens the
/// shared feedback form (`feedback_dioxus`) under a line that names the game
/// and the verdict shown. The form shows exactly what Send sends, to Bear
/// Down's own `/api/feedback`, and sends nothing until the fan writes a
/// reason and taps Send. Because the fan sends it on purpose, it is offered
/// under Do Not Track and Global Privacy Control too. The `role="group"`
/// names the matchup so screen reader users can tell the games apart
/// (WEB-204).
#[component]
fn DisagreeBox(assessment: Assessment, matchup: String, shown: String) -> Element {
    let mut open = use_signal(|| false);
    let group_label = format!("Feedback on {matchup}");
    if !open() {
        return rsx! {
            div { class: "disagree", role: "group", aria_label: "{group_label}",
                button {
                    r#type: "button",
                    class: "disagree-button",
                    aria_expanded: "false",
                    onclick: move |_| open.set(true),
                    "{disagree_text::BUTTON}"
                }
            }
        };
    }
    if !takes_feedback(&page_host()) {
        let site = format!("https://{}", live::SITE_HOST);
        return rsx! {
            div { class: "disagree open", role: "group", aria_label: "{group_label}",
                p { role: "status",
                    "{disagree_text::ELSEWHERE} "
                    a { href: "{site}{keep_team(\"/\", Some(&assessment.team))}", "{disagree_text::ELSEWHERE_LINK}" }
                }
            }
        };
    }
    let asking = Asking {
        id: format!("disagree-{}", assessment.game),
        title: disagree_text::TITLE.to_string(),
        intro: disagree_text::INTRO.to_string(),
        note: disagree_text::PROMPT.to_string(),
        note_required: true,
        rating: false,
    };
    rsx! {
        div { class: "disagree open", role: "group", aria_label: "{group_label}",
            p { class: "disagree-shown",
                "You disagree with \u{201c}{shown}\u{201d} for {matchup}."
            }
            FeedbackForm {
                product: feedback::product(),
                about: assessment.about(),
                asking,
                on_close: move |()| open.set(false),
            }
            // The one privacy line, beside the form it is about
            // (design_system decision 0001, point 9).
            p { class: "privacy",
                "{PRIVACY_LINE} "
                a { href: privacy_href(&assessment.team), "Privacy" }
            }
        }
    }
}

/// The host this page was opened on, or nothing off the browser.
fn page_host() -> String {
    window()
        .and_then(|window| window.location().hostname().ok())
        .unwrap_or_default()
}

/// The browser window, or `None` off the browser: a screen test on the
/// pretend device (`screens.rs`) runs natively, where `web_sys` can't be
/// called.
pub(crate) fn window() -> Option<web_sys::Window> {
    if cfg!(target_arch = "wasm32") {
        web_sys::window()
    } else {
        None
    }
}

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

fn session_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.session_storage().ok().flatten()
}

/// Records `key` in `storage` and says whether it was new. Without storage
/// it says yes, so at worst an exposure is sent twice.
fn mark_once(storage: Option<web_sys::Storage>, key: &str) -> bool {
    let Some(storage) = storage else {
        return true;
    };
    if storage.get_item(key).ok().flatten().is_some() {
        return false;
    }
    let _ = storage.set_item(key, "1");
    true
}

/// Posts `body` to `path`, one of Bear Down's own `/api/` routes, without
/// waiting for it, where the address has them. `keepalive` lets it finish if the
/// fan leaves the page. The mode is `cors` so the browser names the page's
/// origin, which the Worker checks, whatever the Referrer-Policy.
fn post(path: &str, body: &str) {
    let Some(window) = web_sys::window() else {
        return;
    };
    if !takes_feedback(&page_host()) {
        return;
    }
    let headers = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&headers, &"Content-Type".into(), &"application/json".into());
    let init = web_sys::RequestInit::new();
    init.set_method("POST");
    init.set_mode(web_sys::RequestMode::Cors);
    init.set_credentials(web_sys::RequestCredentials::Omit);
    init.set_redirect(web_sys::RequestRedirect::Error);
    init.set_headers(&headers);
    init.set_body(&body.into());
    let _ = js_sys::Reflect::set(&init, &"keepalive".into(), &true.into());
    let request = window.fetch_with_str_and_init(path, &init);
    wasm_bindgen_futures::spawn_local(async move {
        let _ = wasm_bindgen_futures::JsFuture::from(request).await;
    });
}

#[cfg(test)]
mod tests {
    const INDEX_HTML: &str = include_str!("../index.html");
    const DIOXUS_TOML: &str = include_str!("../Dioxus.toml");
    const EXPECTED_TITLE: &str = "Bear Down: which NFL games to root for this week";

    /// Extracts the `content="..."` value from the first `<meta>` tag matching `attr`.
    fn meta_content<'a>(html: &'a str, attr: &str) -> Option<&'a str> {
        let after = html.split_once(attr)?.1;
        let content = after.split_once("content=\"")?.1;
        Some(content.split_once('"')?.0)
    }

    #[test]
    fn page_head_has_lang_charset_viewport_title_description_and_og_tags() {
        assert!(INDEX_HTML.contains(r#"<html lang="en-US""#));
        assert!(INDEX_HTML.contains(r#"<meta charset="utf-8">"#));
        assert!(
            INDEX_HTML.contains(
                r#"<meta name="viewport" content="width=device-width, initial-scale=1">"#
            )
        );

        // Charset comes first in <head> (WEB-102).
        let Some(head_pos) = INDEX_HTML.find("<head>") else {
            panic!("index.html should have a <head> element");
        };
        let Some(charset_pos) = INDEX_HTML.find(r#"<meta charset="utf-8">"#) else {
            panic!("index.html should declare utf-8 charset");
        };
        let Some(viewport_pos) = INDEX_HTML.find(r#"<meta name="viewport""#) else {
            panic!("index.html should declare viewport");
        };
        assert!(head_pos < charset_pos && charset_pos < viewport_pos);

        // Dioxus 0.7 inserts [web.app].title into <title>, so index.html leaves
        // it empty to avoid a doubled title; keep the title within WEB-101's 60 chars.
        assert!(EXPECTED_TITLE.chars().count() <= 60);
        assert!(INDEX_HTML.contains("<title></title>"));
        assert!(DIOXUS_TOML.contains(&format!("title = \"{EXPECTED_TITLE}\"")));

        // Meta description is 70 to 160 characters (WEB-101).
        let Some(desc) = meta_content(INDEX_HTML, r#"name="description""#) else {
            panic!("index.html should have a meta description");
        };
        let desc_len = desc.chars().count();
        assert!(
            (70..=160).contains(&desc_len),
            "meta description length {desc_len} should be between 70 and 160"
        );

        // Open Graph tags match title, description, type and production URL (WEB-108).
        assert_eq!(
            meta_content(INDEX_HTML, r#"property="og:type""#),
            Some("website")
        );
        assert_eq!(
            meta_content(INDEX_HTML, r#"property="og:title""#),
            Some(EXPECTED_TITLE)
        );
        assert_eq!(
            meta_content(INDEX_HTML, r#"property="og:description""#),
            Some(desc)
        );
        assert_eq!(
            meta_content(INDEX_HTML, r#"property="og:url""#),
            Some("https://bear-down.jimhillr.com/")
        );
        assert!(INDEX_HTML.contains(r#"<div id="main"></div>"#));
    }

    const GUIDE: &str = include_str!("../../docs/user/README.md");
    /// The guide's page on the rooting list, where the disagree button is
    /// explained.
    const ROOTING_GUIDE: &str = include_str!("../../docs/user/rooting-guide.md");

    /// The user guide names the disagree button by the label the page
    /// shows, so a relabel updates the guide in the same PR.
    #[test]
    fn guide_names_the_disagree_button_as_shown() {
        let Some((_, section)) = ROOTING_GUIDE.split_once("## How to tell us a verdict is wrong")
        else {
            panic!("the guide should explain how to tell us a verdict is wrong");
        };
        let section = section.split("\n## ").next().unwrap_or_default();
        let label = format!("**{}**", super::disagree_text::BUTTON);
        assert!(
            section.contains(&label),
            "the guide's section should name the button {label}"
        );
    }

    /// The guide's Getting help quotes the loading message as the page
    /// shows it.
    #[test]
    fn guide_quotes_the_loading_message_as_shown() {
        assert!(GUIDE.contains("\"Loading this week's games\u{2026}\""));
    }
}

/// Removes the place that `bear_down page` writes into the page's HTML
/// (`index.html`, `schedule.html`, ...), once the app has its own to show.
pub(crate) fn remove_prerender() {
    if let Some(prerender) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("prerender"))
    {
        prerender.remove();
    }
}
