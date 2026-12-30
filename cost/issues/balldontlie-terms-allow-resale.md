---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Site-only API protection"
added: 2026-12-29
---

BALLDONTLIE's terms changed on 2026-12-20 (Jim pasted the page on 2026-12-29). Section 6 now lets us "publish, display, distribute, sublicense, sell, or resell Data in its original or modified form", and build "sports data APIs and feeds that compete with BALLDONTLIE". No credit or approval is needed. The rule that kept their data on our own site is gone.

What still holds: we can't share or resell our API key or get around our plan's rate limits (section 7), can't call the data official or say BALLDONTLIE or a league endorses us (7f), and need any league's or team's own permission where a use requires it (section 11). They can change the terms again at any time (section 21), so read them again before opening anything.

1. **Ask Jim one question:** may BALLDONTLIE's scores leave our own site? Either keep them site-only by choice (recommended until a paid API exists: it costs nothing and nobody has asked for a feed), or let a paid API carry them.
2. **Write the answer as an amendment to [cost decision 0005](../docs/decisions/0005-product-api-access-and-endpoint-revenue.md)**: point 4 ("site-only, forever, unless Jim signs a written agreement") and the later "Site-only data never takes a paid pass". If the scores may be sold, set `api_resale = true` in [bear_down/docs/api.toml](../../bear_down/docs/api.toml); API-005 then allows it. If not, say in [api.md](../docs/api.md) that `api_resale` records our choice, not only the vendor's terms.
3. **Look again at the bot check.** Keeping the vendor's terms was the first reason for Turnstile on live scores. What is left is our Cloudflare bill, which the limits per address and the daily cap already hold. Option C in [cost decision 0007](../docs/decisions/0007-first-answer-before-the-visitor-check.md) (no Turnstile, limits only) was marked down only for the terms. Weigh it again, with cost now, at 5x and at 100x. No limit changes without Jim's yes.
4. **Correct the notes that still say the terms forbid a feed:**
   - cost: decisions [0005](../docs/decisions/0005-product-api-access-and-endpoint-revenue.md), [0006](../docs/decisions/0006-site-only-apis-bounded-per-client.md) (the free-feed row and the later note on a feed) and [0007](../docs/decisions/0007-first-answer-before-the-visitor-check.md) (the options table), by amendment; the [API access plan](../docs/plans/2026-12-product-api-access.md); [api.md](../docs/api.md); the API-005 message in `cost/model/src/api_rules.rs`.
   - bear_down decisions, by amendment: [0015](../../bear_down/docs/decisions/0015-live-data-apart-from-the-simulation.md), [0018](../../bear_down/docs/decisions/0018-what-a-fan-needs-beyond-the-guide.md) and [0019](../../bear_down/docs/decisions/0019-odds-computed-on-events-served-by-the-api.md) point 5 (no BALLDONTLIE score in a sold number).
   - bear_down docs: BEAR-T14 in `docs/threat.toml`, `evals.toml` (the closed old address), the [real-time plan](../../bear_down/docs/plans/2026-12-real-time.md), `live/README.md` (`LEGACY_OPEN`) and the [paid API to-do](../../bear_down/issues/paid-live-predictions-api.md).
   - bear_down code comments: `live/wrangler.toml`, `live/src/gate.rs`, `live/src/balldontlie.rs`, `live/src/reply_check.rs`.
   - The [tech radar](../../standards/docs/tech-radar.md) row for BALLDONTLIE.

$0 now, at 5x and at 100x for the notes. One session, after Jim's answer.
