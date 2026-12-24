- Actor: bear_down
- Audit: live-ux
- Target: bear_down

# bear_down live-ux audit, 2026-12-23

Charter: "Make Bear Down useful to a fan of any team, every week of the
season." Rules read: [product-lifecycle.md](../../../standards/docs/product-lifecycle.md),
[web.md](../../../standards/docs/web.md), [evals.md](../../../standards/docs/evals.md),
and [decision 0021](../decisions/0021-one-menu-and-a-place-for-everything.md),
the redesign this is the first live look at.

## Since last look

**Much better.** The last merged live-ux report is
[2026-12-05](2026-12-05-bear_down-live-ux.md). A run on 2026-12-19, on a
local build from before the redesign, still waits in the audit inbox
(`2026-12-19-bear_down-live-ux-bear_down`). Since then every page has one
menu and one look, axe is clean on every page at 393 px and 1280 px in
light and dark, and no page scrolls sideways at 320 px.

Of that waiting run's eight findings, by today's live site:

| Its issue file | Today |
| --- | --- |
| `tables-scroll-by-keyboard` | Done: axe finds none |
| `section-pages-look-like-the-app` | Done (decision 0021 step 3), except the lost team, finding 4 here |
| `help-page-reads-as-bear-down` | Done; how to reach us is [getting-help-reach-us.md](../../issues/getting-help-reach-us.md) |
| `phone-list-on-first-screen` | Done: the first card starts at 566 px of a 727 px viewport (once the consent banner is answered) |
| `near-certain-odds-say-so` | **Still there**: the Broncos read "100%" at 99.996% while Standings says "In the hunt" |
| `past-week-in-the-address` | **Still there**: week 13 leaves the address at `/`, and a reload returns to this week |
| `shared-team-link-paints-its-team` | **Still there**: `/?team=DET` serves the Bears' page with JavaScript off |
| `section-pages-in-the-sitemap` | **Still there**: no canonical or Open Graph on Standings, Injuries, Stats, Help or Money; `/help` and the team stats pages aren't in the sitemap |

The harvest should drop the four done files from that patch and keep the
four still there. They aren't filed again here.

## Scope

- The live site, `https://bear-down.jimhillr.com`, commit `fa731a2`
  (deployed 2026-12-23 19:08 UTC), week 16, no game on. Code read at
  `main` `7381987`.
- Playwright (Chromium) on 18 addresses: the seven places, three with
  another team, two team stats pages, Money, the four Help pages and an
  unknown path, at 1280 px and a Pixel 5 in light and dark and at 320 px
  in light, with axe (WCAG 2.0 to 2.2 A and AA, and best practice).
- Flows: consent (reject, choose), the three goals, Why it
  matters, the disagree form, past weeks, the menu with a team, Back, the
  star, in and out of market, Support, JavaScript off, Global Privacy
  Control with Do Not Track, a 503 from the data, and keyboard order.
- One mobile Lighthouse run each of `/`, `/watch` and `/standings`.
- Telemetry and feedback requests were caught in the browser: nothing was
  sent. Screenshots are in the audit inbox folder.

## Findings

1. **Schedule, Watch and How it works are served with their head
   commented out.** No title, description, canonical, icon or Open Graph
   tag reaches a browser or a crawler (WEB-101, 103, 108): the page
   writer puts the title into the `<title>` named in an HTML comment and
   swallows the comment's end. The tags are in the file's text, so its
   test passes. Lighthouse on `/watch`: `meta-description` fails, SEO
   0.91.
   [place-pages-head-is-in-a-comment.md](../../issues/place-pages-head-is-in-a-comment.md)
2. **Saturday's two games have no channel, nine days after the league
   named it.** Bengals at Colts and Commanders at Vikings (Dec 26) say
   "not set yet"; NFL.com's Dec 14 story has both on NFL Network. The
   Vikings' plan reads "$19.99 for 1 of 3 games". Commanders at Vikings
   is also the Bears' second biggest game this week. The live
   `watch-freshness.json` names both games. NFL.com was read through a
   search summary, since the sandbox can't open it.
   Not filed: fixed in [PR 2046](https://github.com/jimhillr/monorepo/pull/2046).
3. **Every place has the same tab title once the app runs.** All four
   read "Bear Down: which NFL games to root for this week".
   [tab-title-names-the-place.md](../../issues/tab-title-names-the-place.md)
4. **Standings, Injuries, Stats, Help and Money forget the fan's team.**
   From `/?team=DET`, Standings then Picks opens the Bears. A starred
   team survives; a picked or shared one doesn't.
   [league-pages-keep-the-fans-team.md](../../issues/league-pages-keep-the-fans-team.md)
5. **Watch paints its flex warning late.** The note that a game may be
   switched to a channel the plan lacks isn't in the served page. It is
   the largest paint, at 4.2 s against a 2.5 s budget (performance 0.83;
   `/` scores 0.96 and `/standings` 1.0).
   [watch-page-prerenders-its-flex-notes.md](../../issues/watch-page-prerenders-its-flex-notes.md)
6. **One link is too small at 320 px.** "How it works" in the guide's
   footer line, 79 by 19 px: axe `target-size` (serious), the only axe
   failure found.
   [footer-link-tall-enough-at-320.md](../../issues/footer-link-tall-enough-at-320.md)
7. **Kickoffs are in Eastern time, freshness in UTC.** "Updated
   2026-12-23 18:34 UTC" sits under "Fri, Dec 25 · 1:00 PM ET".
   [freshness-times-in-the-fans-time.md](../../issues/freshness-times-in-the-fans-time.md)
8. **Nothing filed finding 2 because eval results stopped being kept.**
   The eval for games with no channel would fail today, but the
   `evals-results` branch that triage reads was last written on
   2026-11-28. The cause is unknown: this audit has no access to the workflow
   runs.
   Not filed: the harvest found this was a stale copy of the branch. The [Cookbook audit](../../../cookbook/docs/audits/2026-12-23-cookbook-requirements-reality.md) of the same day read verdicts generated 2026-12-23 03:54 UTC.

## Smaller notes

- On a phone's first visit the consent banner covers the goal tabs and
  the top pick, so the answer the fan came for is hidden until they
  choose. While it is open the page also ends in up to 460 px of blank
  space, since the room kept for it is its greatest height, not its real
  one (`design_system/css/elements.css`, `body:has(.ds-consent)`).
- "11 games that don't matter to the Bears" includes Rams at Seahawks,
  which its own card calls "Too close to call" and which is the second
  pick under Make the playoffs. The fold's games also restart at #1.
- Total Blocking Time is 230 ms on `/` and 210 ms on `/watch`, just over
  WEB-303's 200 ms, from one lab run each. The first load is 588 KiB, of
  which the wasm is 489 KB: inside WEB-304's 600 KB, up from 372 KB
  (gzip) on 2026-12-19.
- The home page's canonical stays `/` after moving to another place in
  the app. Harmless to crawlers, which load each address.
- `lang` is `en` on the app's pages and `en-US` on the static ones.

What works well: no console errors besides the blocked Turnstile and the
deliberate 404; hashed files cached for a year and Brotli on; a visible
focus ring on every control in a sensible order; Reject stores only the
choice; with Global Privacy Control there is no banner and nothing is
sent; the disagree form names exactly what it sends and sent exactly that;
Injuries opens on the fan's game; an old week says plainly how it was
rebuilt; `/stats/ZZZ` is a real 404.

## Already tracked

- The four findings still waiting in the inbox, in the table above.
- How a fan reaches us: [getting-help-reach-us.md](../../issues/getting-help-reach-us.md).
- Privacy links go to the guide:
  [privacy-note-becomes-link.md](../../issues/privacy-note-becomes-link.md).
- Lighthouse in CI and the site check, which would catch findings 1 and
  5: `issues/web-standard-phase-2-lighthouse-ci.md` and
  `issues/web-standard-phase-3-site-check.md`.

## Not checked

- Live scores and the odds API in the browser: Turnstile's host is
  blocked in the audit sandbox. That is also why the pages said "Couldn't
  check for newer odds" here, so it isn't a finding.
- A page while games are on, a playoff week, Safari and Firefox, and
  screen readers by ear.
- The channels of week 17's games against the league's own listing.
