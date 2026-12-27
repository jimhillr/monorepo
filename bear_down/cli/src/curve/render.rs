//! The yearly file's text. Six decimals: far finer than the standard
//! errors, and coarse enough that every machine writes the same digits.

use std::fmt::Write as _;

use bear_down_clinch::curve::{Curve, Yearly};

pub fn render(yearly: &Yearly) -> String {
    let mut text = format!(
        "\
# How often a team wins, from the two records and who is at home. No betting
# lines and no ratings. Written by `bear_down curve`; never edit it by hand.
# When to run it: docs/runbooks/yearly-curve.md. What it means: decision 0027,
# point 3. The games behind it are in games.csv, next to this file.
#
# chance the home team wins = 1 / (1 + e^-(home_edge + slope x gap))
# At a neutral site, home_edge is left out.

[seasons]
from = {}
to = {}

# Regular-season games. The curves leave out ties and neutral sites.
[counts]
played = {}
ties = {}
neutral = {}

# How often the home team wins between even teams: from the lowest end of the
# 95% ranges of the two late curves below to the highest.
[home_range]
low = {:.6}
high = {:.6}
",
        yearly.seasons.from,
        yearly.seasons.to,
        yearly.counts.played,
        yearly.counts.ties,
        yearly.counts.neutral,
        yearly.home_range.low,
        yearly.home_range.high,
    );
    curve(
        &mut text,
        "Week 10 on. gap = home win percentage - away win percentage.",
        "late",
        &yearly.late,
    );
    curve(
        &mut text,
        "The same for the last five seasons, for home_range only.",
        "late_last_five",
        &yearly.late_last_five,
    );
    text.push_str(
        "
# The whole season. gap = home rating - away rating, and a team's rating is
# (wins + games x start) / (games played + games), with
# start = 0.5 + kept x (last season's win percentage - 0.5).
",
    );
    let season = &yearly.whole_season;
    let _ = write!(
        text,
        "\n[whole_season.opening]\ngames = {:.1}\nkept = {:.1}\n",
        season.opening.games, season.opening.kept
    );
    numbers(&mut text, "whole_season.curve", &season.curve);
    text
}

fn curve(text: &mut String, comment: &str, name: &str, curve: &Curve) {
    let _ = write!(text, "\n# {comment}");
    numbers(text, name, curve);
}

fn numbers(text: &mut String, name: &str, curve: &Curve) {
    let _ = write!(
        text,
        "\n[{name}]\ngames = {}\nhome_wins = {}\nhome_edge = {:.6}\nhome_edge_error = {:.6}\nslope = {:.6}\nslope_error = {:.6}\n",
        curve.games,
        curve.home_wins,
        curve.home_edge,
        curve.home_edge_error,
        curve.slope,
        curve.slope_error,
    );
}
