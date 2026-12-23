---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "User feedback / Phase 7: QuickVote"
order: 71
added: 2026-11-28
---

Step 1 of 3 moving "Disagree? Tell us why" (`DisagreeBox` in `web/src/main.rs`, events in `web/src/feedback.rs`) onto the shared feedback form instead of a `QuickVote` (decision 0020 points 4 and 6, [the user feedback plan](../../standards/docs/plans/2026-11-user-feedback.md#what-already-exists-and-how-it-fits)): give Bear Down its own `/api/feedback` on **bear-down.jimhillr.com**. The shared form posts only to its page's own origin, and `feedback_worker` refuses anything but `Sec-Fetch-Site: same-origin`, so `api.bear-down` can't take it.

The shared form already carries what the page showed (`feedback_model::About`: item, shown, variant), skips "What is it about?" for a product with one topic, and `feedback_worker`'s table keeps it (`about_item`, `about_shown`, `variant`), since 2026-12-23.

Recommended: a Workers route `bear-down.jimhillr.com/api/*` in `infra` (zones) to the live Worker (`bear_down/live`), so Pages keeps serving every page and only `/api/*` reaches the Worker ($0, one route, no new Worker). The other way is Blue Eel's phase 6 shape, the whole site served from a Worker with static assets: a bigger move that leaves Pages' deploys behind. Then, in `bear_down/live`:

- mount `feedback_worker::handle_feedback` at `/api/feedback` with product `bear-down`, one topic `verdict`, and its own rate-limit binding;
- add `POST /api/exposure` for the A/B exposures (sent only after consent, `CONSENT_HASH`) into an `exposures` table (arm, season, week, tab, team, day; no id), with the same front-door checks as `feedback_worker`;
- commit the migration (`feedback_worker::migration()` plus the exposures table) in `bear_down/live/migrations/`;
- update the threat model and `docs/privacy.toml` (what is kept, where, for how long: notes about 90 days, as the form says today).

Next: [the form itself](user-feedback-phase-7-form.md), then [the weekly per-arm summary](user-feedback-phase-7-arm-summary.md).
