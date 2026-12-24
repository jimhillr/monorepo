# Test fixtures

`games.csv` holds 13 rows cut unchanged from nflverse
[`games.csv`](https://github.com/nflverse/nfldata/blob/master/data/games.csv),
downloaded 2026-11-26, with the original header and all 46 columns. The rows
were picked to cover the cases the parser handles:

- regular-season home and away wins, and a tie (`2026_05_NYG_WAS`)
- neutral sites: an international game (`2026_01_SF_LA`) and the Super Bowl
- every playoff round but the wild card (`DIV`, `CON`, `SB`), with the
  2025 playoffs dated in 2026
- unplayed games with empty scores (`2026_12_*`)
- a quoted empty column (`2022_04_MIN_NO`) and the oldest season (1999)
- week 11 listed after week 12, to test sorting

To refresh, copy the same game ids out of a new download.

## seasons.csv

`seasons.csv` holds every 2002 to 2025 game, regular season and playoffs,
from the same download. It keeps only the 13 columns the parser reads, in
their original order, to stay small. The standings tests replay each season
and check the seeds against the real playoff games. 2002 is the first season
with today's divisions.

To refresh or add a season, filter a new download to those seasons and
columns.

## season-2026-week-15.csv

`season-2026-week-15.csv` holds the 2026 regular season as it stood before
week 16, in the same 13 columns, downloaded 2026-12-24. It is a real season
with a team out of the race while fewer than seven teams are ahead of it
(the Cowboys). Never refresh it: with later scores it tests nothing.

## kickoffs.csv

`kickoffs.csv` holds the kickoff time (`gametime`, US Eastern) of every 2014
to 2025 regular-season game, from the same download (2026-12-22).
`seasons.csv` leaves times out, and the tests that read it count on that;
the flex model's eval adds these to tell a Sunday, Monday or Thursday night
game from a Sunday afternoon one.

## live-snapshots.csv

`live-snapshots.csv` holds every 2011 to 2025 game's score at nine points
on the clock (50, 40, 30, 20, 15, 10, 5, 2 and 1 minutes left in
regulation), cut from nflverse's
[play-by-play](https://github.com/nflverse/nflverse-data/releases/tag/pbp)
files (CC-BY-4.0, from nflverse's nflfastR), downloaded 2026-12-21. Each
row is the first play at or after that point with a team on the ball:
the home team's margin before the play, who had the ball, the pregame
line, the final margin and nflverse's own estimate (`vegas_home_wp`) for
comparison. The in-game win chance is fitted and scored on it
(`backtest::live_games`, the "In-game win chances" section of
[the model scorecard](../../docs/model-scorecard.md)). 2011 is the first
season with today's kickoff spot.

To refresh or add a season, download the seasons' `play_by_play_YYYY.csv.gz`,
unzip them and run, from the `bear_down` folder,
`cargo run --release -p bear_down_cli -- live-snapshots --out core/fixtures/live-snapshots.csv <files>`,
then `bear_down backtest`.
