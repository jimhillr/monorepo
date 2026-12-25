---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Count visitors and visits"
order: 40
added: 2026-12-25
---

Count Cookbook's daily visitors and visits on its own server, as Bear Down does ([Bear Down decision 0023](../../bear_down/docs/decisions/0023-count-visitors-without-tracking.md)), and its monthly signed-in people exactly (a count of accounts seen in the month, from its own database). PostHog counts only people who agree to it, so its numbers are lower and stay for what it is good at. Second product to need it, so first move `bear_down/live/src/visits.rs` (the sketch, the day, the range) and the page's rules in `bear_down/web/src/visits.rs` into a shared-plane library both use; each product keeps its own endpoint, storage, admin page and privacy page. Update `docs/privacy.toml` before it ships, and skip sessions of `jimhillr-evals`.
