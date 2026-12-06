---
kind: todo
priority: backlog
tags: [agent-generated]
epic: blueeel future
order: 10
added: 2026-11-29
---

Write a decision record in `blueeel/docs/decisions/` that asks Jim what `blueeel` is for, and open its PR with the `needs-human` label. Two projects are called Blue Eel: the live letter and word tracing app (`sparkhill/blue_eel`, which even stores its settings under `blueeel.*` keys) and this top-level stub, a one-page Dioxus 0.6 welcome screen with no lessons, no requirements, no evals, no deploy and no users. It still counts as a product in decision 0019 and `chores/src/tiers.rs`, so it takes product slots and audit runs. Options to give, each with its money cost ($0 on every option) and Claude Code effort: (1) retire it and fold any wanted copy into Blue Eel's site, removing it from `mise.toml`, decision 0019's table, `tiers.rs`, `standards/reviewers.toml` and `naming.md` (no deployed resource to retire); (2) keep it as the future lessons app under the Blue Eel brand, with its own requirements and a deploy; (3) rename it to a distinct product. Until Jim picks, leave the root issue `pages-deploys-smoke-playwright-tests-blueeel.md` alone, since deploying the stub would publish promises the app doesn't keep. Found by the blueeel actor's requirements-reality audit: [report](../docs/audits/2026-11-29-blueeel-requirements-reality.md).
