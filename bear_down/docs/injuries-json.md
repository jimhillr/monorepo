# injuries.json

This week's injury reports (BEAR-020), as `bear_down injuries` reads them
from nflverse's [`injuries`](https://github.com/nflverse/nflverse-data/releases/tag/injuries)
release (CC-BY-4.0) in every release build. It is the port of the injuries
section in [decision 0018](decisions/0018-what-a-fan-needs-beyond-the-guide.md):
the `/injuries` page is written from it, so another seat (the named
BALLDONTLIE one) would only need to write the same file. It keeps only
what a fan reads: no player ids and no headshot links (rule 4). The code
is [cli/src/injuries.rs](../cli/src/injuries.rs) and the page
[cli/src/injuries_page.rs](../cli/src/injuries_page.rs); change them and
this file together.

When nflverse's file or the schedule can't be read, the build writes a
page that says so and no `injuries.json`, so the `cd` eval
`live-injuries-fresh` fails instead of an old file passing it. It is one
line of compact JSON, so that eval can look for `"behind":false`:

```json
{"format":"bear-down-injuries/1","season":2026,"week":14,"report_week":14,"updated_at":"2026-12-13T17:01:13Z","built_at":"2026-12-14T03:03:29Z","behind":false,"source":"nflverse injuries","license":"CC-BY-4.0","games":[{"id":"2026_14_CHI_MIA","away":"CHI","home":"MIA","gameday":"2026-12-13","gametime":"13:00"}],"byes":["ARI","DAL"],"final_reports":["CHI"],"teams":{"CHI":[{"name":"Colston Loveland","position":"TE","injury":"Knee","practice":"Did not practice","status":"Out"}]}}
```

| Field | Meaning |
| --- | --- |
| `format` | Always `bear-down-injuries/1`. |
| `season` | The latest season in the schedule. |
| `week` | The week of the next game still to be played, or `null` once the season is over. |
| `report_week` | The week of the reports shown: `week` once any team's report for it is out, before that the latest week reported. `null` when there are none. |
| `updated_at` | When nflverse last changed its file (its `Last-Modified`), RFC 3339 UTC, or `null`. |
| `built_at` | When the build wrote this, RFC 3339 UTC. |
| `behind` | `true` when `week` is not `null` and `updated_at` is more than 72 hours before `built_at`. nflverse updates every day in season; three days leaves room for a quiet Monday and Tuesday. |
| `source`, `license` | `nflverse injuries` and `CC-BY-4.0`, which the page shows. |
| `games` | The week's games in kickoff order: nflverse `id`, `away` and `home` abbreviations, `gameday` (`YYYY-MM-DD`) and `gametime` (`HH:MM` US Eastern, or `null`). |
| `byes` | Teams with no game in a regular-season week. |
| `final_reports` | The playing teams whose final report is in. nflverse doesn't mark it, so a team counts once any of its players has a status, or once `updated_at` is past the day the report is due (US Eastern): two days before a Saturday, Sunday or Monday game, the day before any other. Every playing team when `report_week` is an earlier week. |
| `teams` | Each playing team's players on the `report_week` report, by abbreviation, Out first, then Doubtful, Questionable and no status, each by name. A team nobody is listed for is left out. |

Each player has `name`, `position`, `injury` (the report's injuries, or
the practice report's before the final one; "Rest (not an injury)" for a
rest day), `practice` (the week's last practice: "Did not practice",
"Limited" or "Full", or `null`) and `status` ("Out", "Doubtful",
"Questionable", or `null`: expected to play when the team is in
`final_reports`, not known yet when it isn't).
