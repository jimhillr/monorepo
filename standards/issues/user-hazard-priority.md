---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

AR-07 in the [adversarial review](../../docs/reviews/2026-12-12-adversarial-review/deck.md). Rule one in `AGENTS.md` puts user trust, privacy and safety first, but an issue file has only `priority` and `backlog`, so four known exposures on live Cookbook (session replay with no consent, the sign-in code reaching analytics, production Auth0 callbacks trusting previews and localhost, PostHog not behind consent) have sat in `backlog` since 2026-11-29. Add `priority: user-hazard` to [issue-management.md](../docs/issue-management.md): `chores next-task` picks it before everything, `chores new-issue` accepts it, the weekly human digest lists each one with its age, and the audit fails a `fix` whose text names a live exposure of users without it. Re-file those four in the same PR. $0.
