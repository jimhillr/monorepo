//! "Watch every game": the cheapest way to watch the team's remaining
//! games at home (BEAR-013). The nightly build works out both plans (the
//! `watch` section of `rooting.json`, `docs/rooting-json.md`); the page
//! only asks whether the fan is in the team's home market, keeps the
//! answer in this browser and shows that plan. Never an address or a
//! location (Jim, 2026-12-05), and no antenna is counted.

use serde::{Deserialize, Deserializer};

use crate::kickoff;

/// Where the in-market answer is kept, in this browser only.
const MARKET_KEY: &str = "bear_down.watch_market";

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Watch {
    pub market: Market,
    pub in_market: Plan,
    pub out_of_market: Plan,
    pub offers: Vec<Offer>,
    /// Deals on those offers, shown beside a plan, never in its total.
    /// Missing in older files.
    #[serde(default)]
    pub deals: Vec<Deal>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Market {
    pub name: String,
    pub description: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Plan {
    pub total_cents: u64,
    pub subscriptions: Vec<Subscription>,
    pub games: Vec<WatchGame>,
    /// The next cheapest plan with other services, at most $10 more.
    #[serde(default)]
    pub runner_up: Option<Box<Plan>>,
    /// What flexes could add (phase 5); missing until the model is on.
    #[serde(default)]
    pub flex: Option<Flex>,
}

/// The flex estimate on a plan: the league moving a Sunday afternoon game to
/// a night slot, and so to another service.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Flex {
    pub expected_cents: u64,
    /// Games over a 10% chance of moving to a service the plan lacks.
    pub games: Vec<FlexGame>,
    /// The plan that covers those games up front, when close in price.
    pub robust: Option<RobustPlan>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct FlexGame {
    pub id: String,
    /// `SNF`, `MNF` or `TNF`.
    pub window: String,
    pub outlet: String,
    pub gameday: String,
    pub chance: f64,
    pub added_cents: u64,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct RobustPlan {
    pub total_cents: u64,
    pub subscriptions: Vec<Subscription>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Subscription {
    pub offer: String,
    pub start: String,
    pub cancel_by: Option<String>,
    pub price_cents: u32,
    pub games: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct WatchGame {
    pub id: String,
    pub gameday: String,
    pub gametime: Option<String>,
    pub away: String,
    pub home: String,
    pub outlets: Vec<String>,
    pub watch: String,
    /// Where the outlets were found: `Some(None)` when the file says null
    /// (the Sunday afternoon rule or not set yet), `None` in files written
    /// before the field, which the page then says nothing about.
    #[serde(default, deserialize_with = "present")]
    pub source: Option<Option<String>>,
    #[serde(default)]
    pub checked: Option<String>,
}

/// Tells a field written as null apart from a missing one.
fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Option<String>>, D::Error> {
    Option::<String>::deserialize(deserializer).map(Some)
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Offer {
    pub id: String,
    pub name: String,
    pub price_cents: u32,
    pub period: String,
    pub source: String,
    pub checked: String,
    #[serde(default)]
    pub note: String,
}

/// A dated, sourced deal on one or more offers (`data/watch/deals.toml`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Deal {
    pub id: String,
    pub offers: Vec<String>,
    pub text: String,
    pub source: String,
    pub checked: String,
    #[serde(default)]
    pub ends: Option<String>,
}

/// The deals for `plan`: each only when the plan buys every offer it
/// names, in the file's order.
pub fn plan_deals(watch: &Watch, plan: &Plan) -> Vec<Deal> {
    watch
        .deals
        .iter()
        .filter(|deal| {
            deal.offers
                .iter()
                .all(|id| plan.subscriptions.iter().any(|s| &s.offer == id))
        })
        .cloned()
        .collect()
}

/// "$37.97".
pub fn dollars(cents: u64) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}

/// A channel or stream code from the data files, in words.
pub fn outlet_name(code: &str) -> &str {
    match code {
        "NFLN" => "NFL Network",
        "PRIME" => "Prime Video",
        "NETFLIX" => "Netflix",
        "YOUTUBE" => "YouTube",
        "LOCAL" => "local station",
        other => other,
    }
}

/// The outlets a fan reads for a game: the local simulcast only matters in
/// market, so it is left out of the list otherwise.
pub fn outlets_label(game: &WatchGame, in_market: bool) -> String {
    let names: Vec<&str> = game
        .outlets
        .iter()
        .filter(|code| in_market || code.as_str() != "LOCAL")
        .map(|code| outlet_name(code))
        .collect();
    if names.is_empty() {
        "Not set yet".to_string()
    } else {
        names.join(", ")
    }
}

/// How a game is watched under the plan, in words.
pub fn watched_on<'a>(game: &WatchGame, offers: &'a [Offer]) -> &'a str {
    match game.watch.as_str() {
        "free" => "Free",
        "unavailable" => "No plan shows it",
        "unknown" => "Channel not set yet",
        id => offers
            .iter()
            .find(|offer| offer.id == id)
            .map_or("", |offer| offer.name.as_str()),
    }
}

/// The line under a game: its outlets and what the plan watches it on.
pub fn game_line(game: &WatchGame, in_market: bool, offers: &[Offer]) -> String {
    if game.watch == "unknown" {
        return watched_on(game, offers).to_string();
    }
    format!(
        "{} · {}",
        outlets_label(game, in_market),
        watched_on(game, offers)
    )
}

/// Where a game's channel comes from (BEAR-013): a dated source for a game
/// the season file lists, or the league's rule for Sunday afternoons.
#[derive(Clone, Debug, PartialEq)]
pub enum ChannelSource {
    /// `text` ("Checked Dec 5" plus any words before the link) and the
    /// link, when the source has one.
    Checked { text: String, url: Option<String> },
    /// Set by the league's CBS and FOX rule.
    Rule,
}

/// Where `game`'s channel comes from, or `None` when the page has nothing
/// to say: not set yet, or a file written before sources were added.
pub fn channel_source(game: &WatchGame) -> Option<ChannelSource> {
    if game.watch == "unknown" || game.outlets.is_empty() {
        return None;
    }
    match &game.source {
        None => None,
        Some(None) => Some(ChannelSource::Rule),
        Some(Some(source)) => {
            let date = game
                .checked
                .as_deref()
                .map(|day| kickoff::label(day, None))
                .unwrap_or_default();
            let (words, url) = match source.find("https://") {
                Some(at) => (
                    source[..at].trim().trim_end_matches(':').trim(),
                    Some(source[at..].trim().to_string()),
                ),
                None => (source.trim(), None),
            };
            let mut text = if date.is_empty() {
                "Checked".to_string()
            } else {
                format!("Checked {date}")
            };
            if !words.is_empty() {
                text = format!("{text}: {words}");
            }
            Some(ChannelSource::Checked { text, url })
        }
    }
}

/// The line under the total that names the runner-up plan: "For $7.04
/// more: FOX One and YouTube TV, 3 subscriptions instead of 7". `None`
/// when the plan has none.
pub fn runner_up_line(plan: &Plan, offers: &[Offer]) -> Option<String> {
    let runner_up = plan.runner_up.as_deref()?;
    let extra = runner_up.total_cents.saturating_sub(plan.total_cents);
    let mut names: Vec<&str> = Vec::new();
    for subscription in &runner_up.subscriptions {
        let name = offers
            .iter()
            .find(|offer| offer.id == subscription.offer)
            .map_or(subscription.offer.as_str(), |offer| offer.name.as_str());
        if !names.contains(&name) {
            names.push(name);
        }
    }
    let services = match names.as_slice() {
        [] => String::new(),
        [one] => (*one).to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    };
    let count = |n: usize| match n {
        1 => "1 subscription".to_string(),
        n => format!("{n} subscriptions"),
    };
    let (now, then) = (plan.subscriptions.len(), runner_up.subscriptions.len());
    let compare = if now == then {
        format!("{}, the same number", count(then))
    } else {
        format!("{} instead of {now}", count(then))
    };
    let price = if extra == 0 {
        "For the same price".to_string()
    } else {
        format!("For {} more", dollars(extra))
    };
    Some(format!("{price}: {services}, {compare}"))
}

/// The line under the total with the expected cost of flexes: "About $3.00
/// more expected from flexes". `None` without an estimate or when flexes
/// can't add anything.
pub fn flex_line(plan: &Plan) -> Option<String> {
    let flex = plan.flex.as_ref().filter(|flex| flex.expected_cents > 0)?;
    Some(format!(
        "About {} more expected from flexes",
        dollars(flex.expected_cents)
    ))
}

/// The night slot a flex moves a game to, in words.
pub fn window_name(code: &str) -> &str {
    match code {
        "SNF" => "Sunday night",
        "MNF" => "Monday night",
        "TNF" => "Thursday night",
        other => other,
    }
}

/// What could happen to one game: "about 30% chance it moves to Thursday
/// night on Prime Video (+$8.99)".
pub fn flex_warning(game: &FlexGame) -> String {
    let percent = (game.chance * 100.0).round();
    format!(
        "about {percent}% chance it moves to {} on {} (+{})",
        window_name(&game.window),
        outlet_name(&game.outlet),
        dollars(game.added_cents)
    )
}

/// The summary of the plan that covers the likely flexes now: "Or cover
/// them now for $8.99 more ($56.96 in all)".
pub fn robust_line(plan: &Plan) -> Option<String> {
    let robust = plan.flex.as_ref()?.robust.as_ref()?;
    Some(format!(
        "Or cover them now for {} more ({} in all)",
        dollars(robust.total_cents.saturating_sub(plan.total_cents)),
        dollars(robust.total_cents)
    ))
}

/// One line of the subscribe-and-cancel plan.
pub fn step(subscription: &Subscription, offers: &[Offer]) -> String {
    let name = offers
        .iter()
        .find(|offer| offer.id == subscription.offer)
        .map_or(subscription.offer.as_str(), |offer| offer.name.as_str());
    let price = dollars(u64::from(subscription.price_cents));
    let games = match subscription.games.len() {
        1 => "1 game".to_string(),
        n => format!("{n} games"),
    };
    match &subscription.cancel_by {
        Some(date) => format!(
            "{name}, {price}: cancel by {} ({games})",
            kickoff::label(date, None)
        ),
        None => format!("{name}, {price} for the rest of the season ({games})"),
    }
}

/// "$8.99 a month" or "$108.00 for the season".
pub fn price(offer: &Offer) -> String {
    let amount = dollars(u64::from(offer.price_cents));
    if offer.period == "season" {
        format!("{amount} for the season")
    } else {
        format!("{amount} a month")
    }
}

/// Whether this browser's answer is "in market" (the default).
pub fn saved_in_market() -> bool {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .and_then(|storage| storage.get_item(MARKET_KEY).ok().flatten())
        .is_none_or(|value| value != "out")
}

/// Keeps the answer in this browser, like the star.
pub fn save_in_market(in_market: bool) {
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(MARKET_KEY, if in_market { "in" } else { "out" });
    }
}

/// The plan for the fan's answer.
pub fn plan(watch: &Watch, in_market: bool) -> &Plan {
    if in_market {
        &watch.in_market
    } else {
        &watch.out_of_market
    }
}

/// The rooting guide's line for one of the team's games this week: the
/// channel and the service that shows it ("FOX · FOX One"). `None` for a
/// game the plan doesn't list (another team's game).
pub fn guide_line(watch: &Watch, game_id: &str, in_market: bool) -> Option<String> {
    let game = plan(watch, in_market)
        .games
        .iter()
        .find(|game| game.id == game_id)?;
    Some(game_line(game, in_market, &watch.offers))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offer(id: &str, period: &str) -> Offer {
        Offer {
            id: id.into(),
            name: "Prime Video".into(),
            price_cents: 899,
            period: period.into(),
            source: "https://example.com".into(),
            checked: "2026-12-05".into(),
            note: String::new(),
        }
    }

    fn game(watch: &str, outlets: &[&str]) -> WatchGame {
        WatchGame {
            id: "2026_16_GB_CHI".into(),
            gameday: "2026-12-25".into(),
            gametime: Some("20:15".into()),
            away: "GB".into(),
            home: "CHI".into(),
            outlets: outlets.iter().map(|code| (*code).to_string()).collect(),
            watch: watch.into(),
            source: Some(None),
            checked: None,
        }
    }

    #[test]
    fn formats_money() {
        assert_eq!(dollars(3797), "$37.97");
        assert_eq!(dollars(10_800), "$108.00");
        assert_eq!(dollars(5), "$0.05");
        assert_eq!(price(&offer("prime", "month")), "$8.99 a month");
        assert_eq!(price(&offer("ticket", "season")), "$8.99 for the season");
    }

    #[test]
    fn names_outlets_and_hides_the_local_station_out_of_market() {
        let netflix = game("netflix-ads", &["NETFLIX", "LOCAL"]);
        assert_eq!(outlets_label(&netflix, true), "Netflix, local station");
        assert_eq!(outlets_label(&netflix, false), "Netflix");
        assert_eq!(outlets_label(&game("unknown", &[]), true), "Not set yet");
    }

    #[test]
    fn says_how_each_game_is_watched() {
        let offers = [offer("prime", "month")];
        assert_eq!(
            watched_on(&game("prime", &["PRIME"]), &offers),
            "Prime Video"
        );
        assert_eq!(watched_on(&game("free", &["YOUTUBE"]), &offers), "Free");
        assert_eq!(
            watched_on(&game("unknown", &[]), &offers),
            "Channel not set yet"
        );
        assert_eq!(
            game_line(&game("unknown", &[]), true, &offers),
            "Channel not set yet"
        );
        assert_eq!(
            game_line(&game("prime", &["PRIME"]), true, &offers),
            "Prime Video · Prime Video"
        );
    }

    #[test]
    fn names_where_each_channel_comes_from() -> Result<(), serde_json::Error> {
        let mut listed = game("prime", &["PRIME"]);
        listed.source = Some(Some(
            "Thursday night window, Prime Video's package: https://example.com/tnf".into(),
        ));
        listed.checked = Some("2026-12-05".into());
        assert_eq!(
            channel_source(&listed),
            Some(ChannelSource::Checked {
                text: "Checked Sat, Dec 5: Thursday night window, Prime Video's package".into(),
                url: Some("https://example.com/tnf".into()),
            })
        );
        listed.source = Some(Some("https://example.com/mnf".into()));
        assert_eq!(
            channel_source(&listed),
            Some(ChannelSource::Checked {
                text: "Checked Sat, Dec 5".into(),
                url: Some("https://example.com/mnf".into()),
            })
        );
        assert_eq!(
            channel_source(&game("fox-one", &["FOX"])),
            Some(ChannelSource::Rule)
        );
        assert_eq!(channel_source(&game("unknown", &[])), None);
        let old: WatchGame = serde_json::from_str(
            r#"{"id":"a","gameday":"2026-12-13","gametime":null,"away":"CLE","home":"CHI","outlets":["FOX"],"watch":"fox-one"}"#,
        )?;
        assert_eq!(old.source, None);
        assert_eq!(channel_source(&old), None);
        let rule: WatchGame = serde_json::from_str(
            r#"{"id":"a","gameday":"2026-12-13","gametime":null,"away":"CLE","home":"CHI","outlets":["FOX"],"watch":"fox-one","source":null,"checked":null}"#,
        )?;
        assert_eq!(channel_source(&rule), Some(ChannelSource::Rule));
        Ok(())
    }

    #[test]
    fn words_the_flex_estimate() -> Result<(), serde_json::Error> {
        let json = r#"{"total_cents":4797,"subscriptions":[],"games":[],
            "flex":{"expected_cents":270,"seasons":[2023,2024,2025],
              "games":[{"id":"2026_16_CHI_GB","window":"TNF","outlet":"PRIME","gameday":"2026-12-24","chance":0.3,"added_cents":899}],
              "robust":{"total_cents":5696,"subscriptions":[]}}}"#;
        let plan: Plan = serde_json::from_str(json)?;
        assert_eq!(
            flex_line(&plan).as_deref(),
            Some("About $2.70 more expected from flexes")
        );
        let flex = plan.flex.as_ref().map(|flex| flex_warning(&flex.games[0]));
        assert_eq!(
            flex.as_deref(),
            Some("about 30% chance it moves to Thursday night on Prime Video (+$8.99)")
        );
        assert_eq!(
            robust_line(&plan).as_deref(),
            Some("Or cover them now for $8.99 more ($56.96 in all)")
        );
        // No estimate, or nothing to add: no line.
        let plain: Plan =
            serde_json::from_str(r#"{"total_cents":0,"subscriptions":[],"games":[]}"#)?;
        assert_eq!(flex_line(&plain), None);
        assert_eq!(robust_line(&plain), None);
        Ok(())
    }

    #[test]
    fn names_the_runner_up_plan() {
        let subscription = |offer: &str| Subscription {
            offer: offer.into(),
            start: "2026-12-06".into(),
            cancel_by: Some("2027-01-04".into()),
            price_cents: 899,
            games: vec!["a".into()],
        };
        let offers = [
            Offer {
                id: "fox-one".into(),
                name: "FOX One".into(),
                ..offer("fox-one", "month")
            },
            Offer {
                id: "youtube-tv".into(),
                name: "YouTube TV".into(),
                ..offer("youtube-tv", "month")
            },
        ];
        let mut plan = Plan {
            total_cents: 3797,
            subscriptions: (0..7).map(|_| subscription("prime")).collect(),
            games: Vec::new(),
            runner_up: None,
            flex: None,
        };
        assert_eq!(runner_up_line(&plan, &offers), None);
        plan.runner_up = Some(Box::new(Plan {
            total_cents: 4501,
            subscriptions: vec![
                subscription("fox-one"),
                subscription("youtube-tv"),
                subscription("fox-one"),
            ],
            games: Vec::new(),
            runner_up: None,
            flex: None,
        }));
        assert_eq!(
            runner_up_line(&plan, &offers).as_deref(),
            Some("For $7.04 more: FOX One and YouTube TV, 3 subscriptions instead of 7")
        );
    }

    #[test]
    fn writes_each_step_of_the_plan() {
        let offers = [offer("prime", "month")];
        let monthly = Subscription {
            offer: "prime".into(),
            start: "2026-12-06".into(),
            cancel_by: Some("2027-01-04".into()),
            price_cents: 899,
            games: vec!["a".into(), "b".into()],
        };
        assert_eq!(
            step(&monthly, &offers),
            "Prime Video, $8.99: cancel by Mon, Jan 4 (2 games)"
        );
        let season = Subscription {
            cancel_by: None,
            games: vec!["a".into()],
            ..monthly
        };
        assert_eq!(
            step(&season, &offers),
            "Prime Video, $8.99 for the rest of the season (1 game)"
        );
    }

    fn sample_watch() -> Watch {
        let plan = |watch: &str, cents: u64| Plan {
            total_cents: cents,
            subscriptions: Vec::new(),
            games: vec![game(watch, &["FOX"])],
            runner_up: None,
            flex: None,
        };
        Watch {
            market: Market {
                name: "Chicago".into(),
                description: "The Chicago TV area.".into(),
            },
            in_market: plan("fox-one", 3797),
            out_of_market: plan("sunday-ticket", 12_598),
            offers: vec![
                Offer {
                    id: "fox-one".into(),
                    name: "FOX One".into(),
                    ..offer("fox-one", "month")
                },
                Offer {
                    id: "sunday-ticket".into(),
                    name: "NFL Sunday Ticket".into(),
                    ..offer("sunday-ticket", "season")
                },
            ],
            deals: Vec::new(),
        }
    }

    #[test]
    fn a_deal_shows_only_beside_a_plan_that_buys_all_its_offers() {
        let subscription = |offer: &str| Subscription {
            offer: offer.into(),
            start: "2026-12-13".into(),
            cancel_by: None,
            price_cents: 999,
            games: Vec::new(),
        };
        let deal = |id: &str, offers: &[&str]| Deal {
            id: id.into(),
            offers: offers.iter().map(|o| (*o).to_string()).collect(),
            text: "A deal.".into(),
            source: "https://example.com".into(),
            checked: "2026-12-14".into(),
            ends: None,
        };
        let mut watch = sample_watch();
        watch.deals = vec![
            deal("bundle", &["fox-one", "espn-unlimited"]),
            deal("fox", &["fox-one"]),
        ];
        let mut plan = watch.in_market.clone();
        plan.subscriptions = vec![subscription("fox-one")];
        let ids = |plan: &Plan| {
            plan_deals(&watch, plan)
                .into_iter()
                .map(|d| d.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&plan), ["fox"]);
        plan.subscriptions.push(subscription("espn-unlimited"));
        assert_eq!(ids(&plan), ["bundle", "fox"]);
        assert!(ids(&watch.out_of_market).is_empty());
        // Older files have no deals.
        let json = r#"{"market":{"name":"a","description":"b"},"in_market":{"total_cents":0,"subscriptions":[],"games":[]},"out_of_market":{"total_cents":0,"subscriptions":[],"games":[]},"offers":[]}"#;
        assert!(serde_json::from_str::<Watch>(json).is_ok_and(|w| w.deals.is_empty()));
    }

    #[test]
    fn the_guide_names_each_team_game_channel_and_service() {
        let watch = sample_watch();
        assert_eq!(
            guide_line(&watch, "2026_16_GB_CHI", true).as_deref(),
            Some("FOX · FOX One")
        );
        assert_eq!(
            guide_line(&watch, "2026_16_GB_CHI", false).as_deref(),
            Some("FOX · NFL Sunday Ticket")
        );
        assert_eq!(guide_line(&watch, "2026_16_KC_DEN", true), None);
    }
}
