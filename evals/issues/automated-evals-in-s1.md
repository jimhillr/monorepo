---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Evals roadmap / Phase 4: Stress and judgment"
order: 80
added: 2026-12-29
blocked_by: deploy/issues/three-d-25-s1-gate.md
---

Run automated evals in `s1` once a product has one ([decision 0002](../docs/decisions/0002-two-piles-of-evals.md), items 4 to 6). Add an `s1` stage to `evals/model/src/evals.rs`, count its results in the automated pile (`evals/model/src/piles.rs`) beside `ci`, and let `http` and `playwright` evals list it. Start with Blue Eel: each persona signs in with the test token signer against the `s1` Worker and its generated data, never against `p1`. The run is on our job runner, on its own schedule, and never holds a deploy: only the rehearsal in deploy decision 0004 does. Done when a broken persona page in `s1` turns the Automated evals light red and names the eval, and an ordinary landing still deploys without waiting for it.
