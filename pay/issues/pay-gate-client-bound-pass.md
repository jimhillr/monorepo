---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Site-only API protection / Phase 2: client-bound pass"
order: 20
added: 2026-12-23
---

Phase 2 of the [site-only API protection plan](../../cost/docs/plans/2026-12-site-only-api-protection.md) ([cost decision 0006](../../cost/docs/decisions/0006-site-only-apis-bounded-per-client.md), points 2 to 4 and 6). In [`pay_gate`](../gate/): the pass payload gains `cb`, the first 8 bytes of HMAC-SHA-256 under the pass key over the caller's client (its IPv4 address, or its IPv6 /64), and `pass::check` takes the caller's client and refuses a pass minted for another; move Bear Down's per-client counts (`bear_down/live/src/clients.rs`, daily random salt, in memory only, no address kept) into `pay_gate` with the limits as parameters (reads a minute and a day, passes an hour) so every product API shares them. In `bear_down/live`: the Worker checks the pass tag itself with keys it reads from the `Scoreboard` object at most once a minute, so a missing, malformed or wrong-client pass costs no Durable Object request, and the breaker's count is kept in memory and written at most once a minute, not on every read. Update BEAR-T7 and BEAR-T11 in `bear_down/docs/threat.toml`, `bear_down/docs/privacy.toml` and the user guide (a keyed hash of the address rides in the pass and sits in memory for the day; never stored). Extend the fuzz target in [pay-gate-site-pass](pay-gate-site-pass.md): a pass never checks for a client it wasn't minted for. Needs phase 1 (PR 1964) on main. $0, about 2 sessions.
