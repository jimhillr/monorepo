---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-15
---

The weekly human issues digest was retired 2026-12-15 (Jim: "That seems unnecessary right, since we have pane doing that now?"). Pane already shows human issues and the resource sweep's orphans, but not the re-checks of settings made by hand that the digest used to ask for. Read `standards/settings.toml` in the snapshot and show each entry whose re-check is due (its schedule against its last check) as a row on Today's Waiting on you and on the Human issues page, with how to answer it ("Human checks" in [evals.md](../../standards/docs/evals.md)). Never show a secret's value (the file holds none). Add a Playwright test for a due and a not-due entry. See [standards decision 0045](../../standards/docs/decisions/0045-deterministic-project-reviews.md) point 7.
