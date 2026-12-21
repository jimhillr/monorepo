- Actor: bear_down
- Audit: user-docs
- Target: bear_down

# bear_down user-docs audit, 2026-12-19

Charter: "Make Bear Down useful to a fan of any team, every week of the
season." Rules read: [product-lifecycle.md](../../../standards/docs/product-lifecycle.md),
[web.md](../../../standards/docs/web.md), [evals.md](../../../standards/docs/evals.md),
plus [User docs](../../../standards/docs/documentation.md#user-docs) and
[user-trust.md](../../../standards/docs/user-trust.md).

## Since last look

First `user-docs` run of this actor. Its earlier reports were
[live-ux, 2026-11-29](2026-11-29-bear_down-live-ux.md) and live-ux and
requirements-reality on 2026-12-05 (still in the audit inbox, not yet
harvested). Since then the guide has grown to cover live scores, the watch
guide, the week ahead, standings, injuries, stats and the accuracy record,
and nearly every step it describes matches the code. It is better on
coverage and worse on length and plain words; one regression
([#1676](https://github.com/jimhillr/monorepo/pull/1676), 2026-12-16)
put garbled text on the page fans see at `/help`.

## Scope

- [docs/user/README.md](../user/README.md) at `004ac9d`, which
  `cli/src/help.rs` serves to fans at `/help` (the footer's Help and
  Privacy links point at its anchors).
- Every claim checked against the code: `web/src/*.rs` (labels, goals,
  storage keys, live-score timings, A/B arms, feedback text),
  `design_system/dioxus` (scheme toggle, support note, money link),
  `core/src/sim.rs` (100,000 seasons, the 0.05-point line), `cli/src/`
  (`/help`, `/money`, `/stats`, `/standings`, `/injuries`),
  [the game-day workflow](../../../.github/workflows/bear-down-gameday.yml)
  and [the feedback export](../../../.github/workflows/telemetry-feedback-export.yml)
  with `standards/scripts/feedback.sh` (notes are never published: true).
- Against the guide standard (DOC-005 to DOC-008 and the style rules) and
  phase gates PH-303, PH-306 and G10 to G11.

## Findings

1. **Garbled text on `/help`.** Getting help reads "Loading this week's
   games" followed by garbage (bytes `c3 a2 c2 80 c2 a6`, a
   double-encoded `…`), added in
   #1676. The app's own string (`web/src/main.rs:179`) is correct, so the
   guide no longer matches what fans see.
   `user-guide-garbled-ellipsis` (done, closed 2026-12-19)
2. **Wrong button name.** "How to tell us a verdict is wrong" tells fans to
   tap "I disagree with your assessment and would like to say why"; the
   button is `disagree::BUTTON`, "Disagree? Tell us why", which the same
   guide uses in Getting help.
   `user-guide-disagree-button-label` (done, closed 2026-12-19)
3. **No way to reach us (PH-306).** Bear Down is `live`, but Getting help
   sends anything other than a verdict to "the person who shared bear_down
   with you". Support requests are still a repo-wide backlog item.
   [getting-help-reach-us](../../issues/getting-help-reach-us.md)
4. **Privacy list misses stored data.** The guide's Privacy section and
   the in-app note name the star, Dark/Light and the A/B id, but not
   `bear_down.watch_market` (In market / Out of market, `web/src/watch.rs`)
   or the session mark behind the once-per-visit ranking event. Nothing
   leaves the device, but the list should be complete.
   [privacy-lists-every-stored-choice](../../issues/privacy-lists-every-stored-choice.md)
5. **Refresh promise is stronger than the schedule.** "Every 10 minutes
   while games finish ... Saturday" is stated as fact. The cron has no
   Saturday-afternoon or early international window, and GitHub ran 1 of
   10 runs on 2026-12-13, 8 hours late (the workflow's own comment).
   Fixed: the guide lists the real check windows and what fans can count on.
6. **Words fans wouldn't use.** The crate name `bear_down` (title, Who
   it's for, three Getting help items), "telemetry service", "Cloudflare
   Analytics Engine", `?view=schedule` as code, "this project's public
   repository" (forge decision 0009 would make it private, and apps never
   link to GitHub), and a stale FAQ about the Yes / No / Confusing buttons
   retired on 2026-12-05.
   Fixed: the guide says Bear Down and our feedback service, links the
   schedule and watch views, and drops the retired buttons item.
7. **One 457-line page, no screenshots.** Sixteen sections served whole at
   `/help`, no contents, no pictures; a phone user scrolls past the watch
   guide and stats to reach Getting help.
   Split into pages with a contents list and the watch plan's screenshot
   (Dec 20); the game card screenshots are
   [user-guide-card-screenshots](../../issues/user-guide-card-screenshots.md).

## Smaller notes

- Checked and true: the 100,000 simulated seasons, the 0.05-point
  "Doesn't matter" line, the goal labels ("{team} Super Bowl", "Make the
  playoffs"/"Playoffs", "NFC North"), live scores polled every 15 s,
  Delayed after 30 s and hidden after 2 min, the link labels for
  standings, injuries and stats, Dark/Light, "Support Bear Down" and
  `/money`, DNT/GPC turning off the ranking event, and notes kept out of
  the public feedback export.
- "Your choice resets to Bears Super Bowl when you reload" is true today;
  [week-ahead-follows-the-goal-tab](../../issues/week-ahead-follows-the-goal-tab.md)
  may change it, and should update the guide.
- The Turnstile pass is described as 15 minutes in two places; the code
  takes the pass's lifetime from the live service, so keep the guide in
  step if that changes.

## Already tracked

- Moving the privacy facts to a standard `/privacy` page:
  [privacy-note-becomes-link](../../issues/privacy-note-becomes-link.md).
- Support requests and in-app guides for every product:
  [phase 5](../../../issues/user-feedback-phase-5-support-requests.md),
  [phase 3](../../../issues/user-feedback-phase-3-in-app-user-guides.md).
- Event-driven odds refresh:
  [odds-compute-container-seat](../../issues/odds-compute-container-seat.md).

## Not checked

- **The live site.** `bear-down.jimhillr.com` is blocked by this sandbox's
  network policy (proxy 403), so every claim was checked against the code
  at `004ac9d`, not the deployed page, and no screenshots were taken.
- The rendered `/help` page itself (not built here); the garbled text is
  read from the source the page embeds with `include_str!`.
- The `/money`, `/standings`, `/injuries` and `/stats` page wording beyond
  their link labels and headings.
