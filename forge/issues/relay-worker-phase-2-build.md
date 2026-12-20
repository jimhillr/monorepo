---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

Phase 2 of [forge decision 0015](../docs/decisions/0015-relay-in-forge.md). Build `forge/relay`, a workers-rs Worker deployed as `jhr-sv-p1-hkkrj6te` with its resource record in `forge/docs/resources/`, carrying the relay code from [secrets/service](../../secrets/service/README.md#relay) (`git_relay.rs`, `routing.rs`, `changes.rs`, `glue_relay.rs`, the webhook-fed change records in `change_feed.rs` and `glue_feed.rs` with their `change_event` RPC method, the branch routes and per-forge write budgets) with the same routes and tests. In secret management add `POST /mint {"host":"relay"}` (a one-hour token good only for the relay) and two Workers RPC methods reachable only through a service binding, `verify_relay_token` and `forge_token(host)`; the relay binds to `jimhillr-secrets` and holds no secret, and the merger's `RELAY` service binding ([relay feed](../merger/README.md#relay-feed)) moves from `jimhillr-secrets` to the relay. Deploy both (secret management changes need Jim's second approval, decision 0010), then call `update_environment` to add the relay's `workers.dev` host to the `jimhillr` environment's allowed hosts so Jim approves it on the card. Add the relay's load eval, `/version.json` and status routes. $0.
