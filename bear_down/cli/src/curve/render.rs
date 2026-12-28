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
# At a neutral site, home_edge is left out. gap = home rating - away rating,
# and a team's rating is (wins + games x start) / (games played + games), with
# start = 0.5 + kept x (last season's win percentage - 0.5).

[seasons]
from = {}
to = {}

# Regular-season games. The curve leaves out ties and neutral sites.
[counts]
played = {}
ties = {}
neutral = {}

# How often the home team wins between even teams: from the lowest end of the
# 95% ranges of the two curves below to the highest.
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
    let _ = write!(
        text,
        "\n# How last season's record counts.\n[opening]\ngames = {:.1}\nkept = {:.1}\n",
        yearly.opening.games, yearly.opening.kept
    );
    text.push_str("\n# Every week, all the seasons.");
    numbers(&mut text, "curve", &yearly.curve);
    text.push_str("\n# The same for the last five seasons, for home_range only.");
    numbers(&mut text, "last_five", &yearly.last_five);
    text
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
