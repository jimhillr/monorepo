# 0011. Any team's guide, picked on the same site

- Status: Accepted
- Date: 2026-11-28
- Builds on: [0002](0002-optimize-super-bowl-odds.md),
  [0007](0007-nfc-north-divisional-mode.md) and
  [0009](0009-cloudflare-pages-nightly-cd.md)

## Context

Jim, 2026-11-28: "We should also make it so that you can pick any team in
the bear_down app and get recommendations." The simulator already measures
every swing on one "focus" team (`SimConfig::focus`), so the work is running
it once per team, writing the explanations for any team, and letting a fan
pick.

## Decision

- **Same site, Bears first.** The site keeps its name, address and Chicago
  Bears theme. The Bears stay the default team.
- **One file per team.** The nightly build writes the Bears' guide to
  `rooting.json`, as before, and every other team's to
  `teams/<team>.json` in the same format, with a new `team` field
  (`docs/rooting-json.md`). The odds object is now `focus` (it was
  `bears`); the page still reads older files.
- **A team picker on the page.** "Your team" in the header lists all 32
  teams. The choice is kept in the address (`?team=DET`, nothing for the
  Bears) so a link opens on that team. Picking is only browsing: a visit
  without `?team=` opens on the Bears unless the fan starred a team with
  the star beside the picker, kept in `localStorage`. The page first kept
  every pick there, until Jim found it opening on the Packers (2026-12-05:
  "Lets make sure it always defaults to bears", then "Maybe we make
  picking a team opt in. Put a star on a team and it will always load that
  team?").
- **Every text names the team.** The explanations, the banner and the page
  say "the Chiefs" and "AFC West title" for a Chiefs fan, the same way they
  say "the Bears" and "NFC North title" for a Bears fan.
- **NFC North mode stays NFC North.** The toggle and its stat show only for
  the four NFC North teams. The goal is the same for all four.
- **The Bears only, for now:** votes (BEAR-010) and the archive of past
  weeks. Votes on other teams' verdicts would mix into the A/B test, whose
  arms were set for the Bears' guide, and the archive would cost 32 times
  the build minutes. Both are backlog issues.
- **Update, 2026-12-05: votes on every team.** Jim, after not finding the
  vote buttons live: "Trust is paramount." Every team's guide now takes
  votes. Each vote and view names its team (the telemetry Worker's
  `team`, missing for the Bears), so the weekly summary keeps the A/B
  tables to the Bears' guide and counts each team under By team. The
  archive is still the Bears' only.
- **Update, 2026-12-13: past weeks for every team.** Once the seasons were
  simulated once for all 32 teams (`bear_down_core::simulate_each`), the
  archive cost about 2.2 times the Bears' alone, not 32 times: measured on
  4 cores with the 13 past weeks of 2026, 2 min 51 s for the Bears' guide
  and archive, 6 min 8 s for every team's. Every other team's past weeks
  are in `archive/teams/<team>/` (`docs/rooting-json.md`), the Bears' stay
  where they were, and Past weeks shows on every team's guide (BEAR-014).
  All 32 teams' past weeks are about 21 MB and 417 files now, up to about
  550 at the end of the regular season, far inside Pages' 20,000 files.
- **Update, 2026-12-24: a page of its own for every team.** The team is in
  the path (`/teams/DET`), not `?team=DET`. `bear_down page` writes
  `teams/<team>.html` beside each guide: the app's page with that team's
  picks, colors, title and link preview already in it, so a shared link
  never shows the Bears first (WEB-201). The Bears stay at `/`, older
  `/?team=` links move to the new address when the app starts, and the
  site's other places still carry `?team=`. That is 31 more files a
  deploy and no more simulating.
- **Update, 2026-12-26: older links redirect at the edge.** A redirect
  rule on the `jimhillr.com` zone
  ([old_links.rs](../../../infra/src/stacks/old_links.rs)) answers
  `/?team=DET` with a 301 to `/teams/DET`, so an older link also shows its
  team at first paint and in its preview. It keeps the whole query, and the
  app drops `team` from it. A link that also has `view=` is still moved by
  the app. The schedule and the watch plan stay one page each, which shows
  the Bears until the app starts for another team: 62 more pages a deploy
  isn't worth it while the team picker's own links go to the guide.

The other options Jim was offered were per-team colors (32 themes through
the design system) and a team-neutral site name and address. Either can
follow without redoing this.

## Cost

$0. The 31 extra guides add about four minutes to the nightly deploy on a
four-core runner (measured: 3 min 43 s for all 32, against about 30 s for
the Bears alone), on free GitHub Actions minutes for a public repo. Pages
gains 31 JSON files of about 50 KB each, far inside the free plan's 20,000
files. No new service.

## Consequences

- A guide for a team whose most recent game was a loss skips the second
  simulation the banner would need, so the nightly build only pays for it
  after a win.
- The Bears-specific requirements (BEAR-001 to BEAR-009) hold for every
  team's guide; BEAR-012 covers the picker.
