---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

AR-01 in the [adversarial review](../../docs/reviews/2026-12-12-adversarial-review/deck.md). Any token with `contents: write`, the agent token included, can create a `chores-*` release or replace its assets, and `gate-land.yml` runs that binary with the key that writes `main`. Live on 2026-12-12 every `chores-*` release reported `immutable: false` and all three rulesets targeted branches. In `src/stacks/github.rs`: turn on immutable releases for the repository, and add a tag ruleset so only GitHub Actions on `main` may create `chores-*` and `*-nightly` tags and nobody may update or delete them, with a guard test like the ones for `main`. If the provider can't set immutable releases, write the human task and its runbook instead. A credential change (decision 0010). $0.
