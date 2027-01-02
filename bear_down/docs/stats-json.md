# stats.json

`bear_down stats` writes `stats.json` (`bear-down-stats/1`), the port of
the team and player stats section
([decision 0018](decisions/0018-what-a-fan-needs-beyond-the-guide.md),
BEAR-021), then the `/stats` and `/stats/<team>` pages from it. Any seat
that fills the section (today the open-data seat, nflverse; the named
SaaS seat would write the same file) writes this format. The Rust types
are in `cli/src/stats.rs` and `core/src/stats/`; change this file with
them.

Teams are nflverse abbreviations (`CHI`, `LA`). Yards are net: passing
yards less the yards lost to sacks. Counts are numbers; sacks can be
halves. Only fields a fan reads are kept: no headshot links and no
fantasy columns (rule 4).

| Field | Type | Meaning |
| --- | --- | --- |
| `format` | string | `bear-down-stats/1`. |
| `season` | number | The season. |
| `built_at` | string | When the site was built, RFC 3339 UTC. |
| `source.name`, `source.license` | string | `nflverse stats_team and stats_player`, `CC-BY-4.0`. |
| `source.updated` | string or null | When nflverse last changed the team stats file (its `Last-Modified`), RFC 3339 UTC. |
| `source.through_week` | number or null | The latest week in the team stats file. |
| `unavailable` | string or null | Why the stats couldn't be read this build. The pages say so and `teams` and `league_leaders` are empty. |
| `behind` | string or null | A sentence saying nflverse is missing games played two or more days before the build; the pages show it. |
| `teams.<team>.games` | number | Regular-season games in the file. |
| `teams.<team>.season[]` | array | `stat` (such as `Points a game`), `value` (one decimal), `rank` (1 is best, teams level share the better rank) and `of` (teams ranked). Points come from the nflverse schedule and are left out when it can't be read. |
| `teams.<team>.last_game` | object or null | `season_type` (`REG` or `POST`), `week`, `game_id`, `opponent`, `result` (`W 24-17`, or null without the schedule), `own` and `opponent_line`: each a line of `completions`, `attempts`, `passing_yards`, `passing_tds`, `interceptions_thrown`, `sacks_allowed`, `carries`, `rushing_yards`, `rushing_tds`, `fumbles_lost`, `sacks`, `interceptions`, `fumble_recoveries`, `penalties`, `penalty_yards`, `field_goals_made`, `field_goals_tried`. |
| `teams.<team>.leaders.<category>[]` | array | The team's top three in `passing`, `rushing`, `receiving`, `tackles`, `sacks` and `interceptions`: `name`, `position`, `team` and the season's numbers among `games`, `completions`, `attempts`, `passing_yards`, `passing_tds`, `interceptions_thrown`, `carries`, `rushing_yards`, `rushing_tds`, `receptions`, `targets`, `receiving_yards`, `receiving_tds`, `tackles` (solo plus assists), `sacks`, `interceptions`. A zero is left out. |
| `league_leaders.<category>[]` | array | The league's top five, the same way. |

A player traded during the season counts all their numbers for their
latest team, as nflverse's season file does.

Only a deploy writes `stats.json`. The pages take newer stats each morning
in season without one ([how](rooting-json.md#stats-and-matchups)).
