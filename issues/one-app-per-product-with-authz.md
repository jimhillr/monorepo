---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

Move each product to one app, with its management, guardian and expert features inside it and gated by our authorization. Jim, 2026-12-12: "At some point we may want to revisit just having one app and handling it all through strong authZ." Jim, 2026-12-14: "I suppose if we have the guardian stuff in the app why not everything. I'm increasingly certain we can likely only have one app with all the functionality guarded by our authz."

The rule is [standards decision 0044](../standards/docs/decisions/0044-one-app-per-product.md) (accepted 2026-12-14): one app per product, the Worker authorizes every call, tokens in memory only, one Content Security Policy, a bundle budget for the adults' pages, and the management Worker kept as the product's API Worker. Blue Eel went first: [sparkhill decision 0006](../sparkhill/docs/decisions/0006-guardian-learner-expert-rights.md) item 13 puts My learners, approvals and data rights in Blue Eel's guardian mode, and My learners is built there behind the guardian sign-in.

What is left is one issue file per step, in the projects that own them:

- Blue Eel: done. The bundle budget was the last step: its experts' pages come as their own wasm file since 2026-12-22 (`sparkhill/blue_eel/src/experts/split.rs`; guardian mode is tested end to end against the real API Worker since 2026-12-19, the experts' and admin's pages moved into Blue Eel on 2026-12-15, and its management hosts were retired for `api.blue-eel.jimhillr.com` on 2026-12-19).
- Cookbook: `cookbook/issues/one-app-with-authz.md`.

Close this file once decision 0044 is accepted and those files are the only record of the work.
