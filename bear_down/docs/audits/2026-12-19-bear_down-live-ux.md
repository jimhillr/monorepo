- Actor: bear_down
- Audit: live-ux
- Target: bear_down

# bear_down live-ux audit, 2026-12-19

Charter: "Make Bear Down useful to a fan of any team, every week of the
season." Rules read: [product-lifecycle.md](../../../standards/docs/product-lifecycle.md),
[web.md](../../../standards/docs/web.md), [evals.md](../../../standards/docs/evals.md).

## Since last look

**Much better.** All ten findings of the
[2026-11-29 report](2026-11-29-bear_down-live-ux.md) were worked and
their issue files closed: the page head has `lang`, a real title,
description, canonical, Open Graph tags and JSON-LD; this week's guide is
prerendered into `index.html` (10 verdicts with JavaScript off);
`robots.txt`, `sitemap.xml`, `llms.txt` and a `404.html` with a real 404
exist; the wasm has a size profile; `_headers` caches hashed assets for a
year; explanations collapse; each game names its odds source; kickoff
times are friendly; no console 404s. The "any team" gap in that report's
smaller notes is closed too: all 32 teams have a guide, colors and
rallying cry.

Bear Down has also grown five section pages since then (standings,
injuries, stats, help, money). Most of this report is about those: they
are where the new problems are.

## Scope

- Commit `004ac9d` (`main`, 2026-12-19). The app built with
  `dx bundle --platform web --release` (dx 0.7.10, wasm-opt 123), then
  the release steps of `cloudflare/mise.toml` run by hand without
  Cloudflare credentials: a fresh 100,000-season simulation of week 15,
  2026 for all 32 teams, 14 past weeks, the prerendered page, standings,
  injuries, stats (nflverse files fetched today) and an empty record.
- **Not the live site.** `bear-down.jimhillr.com` is refused by the audit
  sandbox's network policy (proxy 403), as on 2026-11-29. The build was
  served by a small static server that applies `_headers`, serves
  `name.html` at `/name` and answers unknown paths with `404.html` and a
  404, as Pages does.
- Playwright (pre-installed Chromium) at 1280x800, Pixel 5, iPad Mini
  and 320 px, light and dark; axe-core (`@axe-core/playwright` from
  `web/`) on 11 paths each: `/`, `?team=DET`, `?team=KC`,
  `?view=schedule`, `/standings`, `/injuries`, `/stats`, `/stats/CHI`,
  `/money`, `/help` and an unknown path. Flows: the three goal tabs,
  Disagree with a note (the request was captured and blocked, nothing
  sent), the team picker, Past weeks, JavaScript off, a shared
  `?team=DET` link with the wasm blocked, Do Not Track plus GPC, a 503
  from `rooting.json`, and keyboard tab order. Every request off the
  local server was blocked and logged.
- Screenshots and the raw walk are in the audit inbox folder, not in this
  patch.

## Findings

1. **Section tables can't be scrolled by keyboard on phones.** axe
   `scrollable-region-focusable` (serious) on /standings (8 regions at
   393 px), /injuries (6; 32 at 320 px) and /stats (1-3): the hidden
   columns are out of reach without a pointer (WEB-204). The only axe
   failures anywhere on the site.
   `tables-scroll-by-keyboard` (done by 2026-12-23, not filed)
2. **"100%" playoff odds next to "+0.61% playoff odds".** The Bears are at
   99.631% to make the playoffs; the tile rounds it to 100%, and their own
   game, on the same screen, says it is worth +0.61% playoff odds. A fan
   reads a contradiction, and 100% reads as clinched. `percent()` (in
   two copies) uses no decimals from 10% up.
   [near-certain-odds-say-so.md](../../issues/near-certain-odds-say-so.md)
3. **The section pages look like another site.** /standings, /injuries,
   /stats, /help, /money and 404 use a plain `pages.css` (system font,
   browser link blue), no masthead, no navigation between sections, and
   ignore the fan's Dark/Light choice and team colors; links back go to
   `/` and drop `?team=`. The 404 still says "Bear Down is one page".
   `section-pages-look-like-the-app` (done by 2026-12-23, not filed)
4. **Section pages miss the head tags and the sitemap.** No canonical,
   Open Graph or JSON-LD on any of them (WEB-103, 108, 205); the sitemap
   leaves out /help and the 32 /stats/<team> pages (WEB-105), which
   `llms.txt` links. `lang` is `en` on four pages, `en-US` on three.
   [section-pages-in-the-sitemap.md](../../issues/section-pages-in-the-sitemap.md)
5. **A shared team link paints the Bears first.** `/?team=DET` serves the
   Bears' prerendered guide, title and Open Graph tags; the Lions appear
   only once the wasm runs, and never with JavaScript off or in a link
   preview (WEB-201, WEB-306).
   [shared-team-link-paints-its-team.md](../../issues/shared-team-link-paints-its-team.md)
6. **The help page says `bear_down` and shows a garbled character.** Its
   heading is "bear_down user guide", the text says "bear_down is for…",
   and a wrongly encoded ellipsis in `docs/user/README.md` renders as
   "gamesâ¦". "Getting help" has no way to reach us but the Disagree form.
   `help-page-reads-as-bear-down` (done by 2026-12-23, not filed)
7. **A past week isn't in the address.** Choosing Week 13 changes the
   page but not the URL: no bookmark, no sharing, reload returns to this
   week, and Back leaves the site.
   [past-week-in-the-address.md](../../issues/past-week-in-the-address.md)
8. **On phones the list starts below the first screen.** On a Pixel 5 the
   first game card's top is at 859 px of an 851 px screen: masthead,
   gameday banner, four odds tiles and four section links come first.
   `phone-list-on-first-screen` (done by 2026-12-23, not filed)

## Smaller notes

- **The wasm grew 38% in two weeks.** 955,944 bytes raw and 371,793
  gzipped today, against 694,514 and 260,589 in `web/README.md`'s
  2026-12-05 table. With the 14,558-byte gzipped JS loader that is still
  under WEB-304's 600 KB, but at this rate it reaches it in about a month.
  Worth re-measuring in the README and watching in Lighthouse CI.
- On desktop the goal toggle (Bears Super Bowl, Make the playoffs, NFC
  North) sits in the left column under the section links, about 780 px
  down, away from the list it re-ranks.
- The "Full schedule and streaming guide" link in the top game card is
  19 px tall. It is inline text, so WCAG 2.5.8's inline exception covers
  it, but it is the one small tap target on the page.
- The first "Why it matters" line of a team's own game reads "The Bears'
  own game: a win over the Bills.", which says nothing the matchup
  doesn't.
- Picking a team replaces the history entry, so Back after a pick leaves
  the site rather than returning to the Bears. Probably intended; noted
  for item 7.
- The /injuries page is about 32,000 px tall on a phone (all 16 games, both
  teams each). The guide links straight to the fan's team (`#chi`), which
  helps; a jump list at the top of the page would help the rest.
- `percent()` exists twice, `web/src/data.rs` and `cli/src/prerender.rs`;
  finding 2 has to change both.

What works well: no console errors or failed requests on any page
besides the blocked off-site calls and the deliberate 404; no horizontal
page scroll at 320 px; dark mode passes axe contrast everywhere; a visible
2 px focus ring on every control in a sensible tab order; the Disagree
form names the game and verdict, caps the note at 200 characters, sends
exactly the documented fields to telemetry and says "Thanks for telling
us why. It was sent."; with Do Not Track and GPC on, no exposure event is
sent (only the live scoreboard is fetched); a 503 from `rooting.json`
shows "Couldn't load this week's rooting guide. The server answered
503."; no page links to GitHub.

## Already tracked

- Live scores and the guide read from the odds API, which keeps the
  prerender as first paint: `page-reads-odds-api` (since done)
  (finding 5 should land with or after it).
- The week ahead missing from the prerender:
  `week-ahead-in-prerender` (since done).
- The privacy note becoming a link:
  [privacy-note-becomes-link.md](../../issues/privacy-note-becomes-link.md).
- Lighthouse CI and the site check (would catch findings 4 and 5):
  `issues/web-standard-phase-2-lighthouse-ci.md`,
  `issues/web-standard-phase-3-site-check.md`.

## Not checked

- The live site itself: its real headers, Brotli sizes, `version.json`,
  Web Analytics beacon, Turnstile and the live scoreboard (network policy
  blocked the hosts, so live scores showed kickoff times).
- The published record (`record.json` was built empty, without D1), so
  "How accurate is this?" showed only the backtest.
- Lighthouse scores and Core Web Vitals; Safari and Firefox; a playoff
  week; the "Am I in market?" help in depth.
