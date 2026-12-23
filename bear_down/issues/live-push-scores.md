---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Site-only API protection / Phase 4: push"
order: 40
added: 2026-12-23
---

Phase 4 of the [site-only API protection plan](../../cost/docs/plans/2026-12-site-only-api-protection.md) ([cost decision 0006](../../cost/docs/decisions/0006-site-only-apis-bounded-per-client.md), point 5): push live scores instead of being polled. First a spike: confirm workers-rs 0.9 has the WebSocket Hibernation API (`accept_web_socket`, the `websocket_message` and `websocket_close` handlers); if not, use server-sent events from the object and say so in the PR. Then `GET /v1/live/socket` on the live Worker: `Origin` must be the site, the client-bound site pass arrives in `Sec-WebSocket-Protocol`, the `Scoreboard` object accepts the socket and sends the `bear-down-live/1` file after every poll of the source. Limits: 6 open sockets and 30 connects an hour per client, 20,000 sockets in all, a socket closes after an hour, and a socket that sends anything is closed. The breaker counts connects and fallback reads, never pushes, so connected fans keep scores when it is spent. The page (`web/src/main.rs`, `poll_live`) opens the socket when visible and online, closes it when hidden, and falls back to today's polling when the socket fails twice. Add the endpoint to `docs/api.toml` (`site-only`, `balldontlie`), the route to the load evals (`live-*-under-load` in [evals.toml](../evals.toml)), a test that a deploy dropping every socket reconnects with jitter, and BEAR-T7 in the risk model. Needs [pay-gate-client-bound-pass](../../pay/issues/pay-gate-client-bound-pass.md). $0, about 4 sessions. Game detail and Web Push alerts stay in [live-push-and-game-detail](live-push-and-game-detail.md).
