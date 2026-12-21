---
kind: fix
priority: priority
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 70
added: 2026-12-20
---

The gate's webhook handler does all its work before it answers: it signs in, reads files, posts a check run, edits labels and may read five pull requests ([`coord_glue::webhook`](../merger/src/coord_glue.rs)). GitHub ends the connection at 10 seconds and records the delivery as failed ([GitHub's documented limits](../docs/research/2026-12-github-limits.md)). The reviewer's webhook waits up to 3 seconds on purpose before it re-reads reviews ([`reviewer/src/glue.rs`](../reviewer/src/glue.rs) `still_unapproved`).

Fix, rule 4 of [forge decision 0019](../docs/decisions/0019-github-inside-its-documented-limits.md): check the signature, hand the event to the coordinator's Durable Object (or `wait_until`), and answer 202 within 2 seconds. The object works events one at a time, which also keeps the gate's GitHub calls serial. Drop a delivery whose `X-GitHub-Delivery` id was already handled, since a redelivery reuses it. Same for the reviewer.

Cost now, at 5x and at 100x: none.
