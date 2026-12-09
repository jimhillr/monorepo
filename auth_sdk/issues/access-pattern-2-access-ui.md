---
kind: todo
priority: priority
tags: [agent-generated]
epic: "One access pattern / Phase 2: People and access page"
order: 20
added: 2026-12-09
---

New crate `auth_sdk/access_ui`: the shared Dioxus People and access page every management app mounts, shown only to someone with `appoint`. It lists access requests by email with approve (pick a level from `levels.toml`) and decline, people and their level with change and remove, the admin marked "set in the repo", and the history in plain words; and a shared "no access" page that records a request and tells the person the admin will see it. Written for a non-engineer, with its threat model, evals and a section for admins in `auth_sdk/docs/user/`. Never links to GitHub. Builds on phase 1, `auth_sdk_authz` with the `levels` feature ([README](../authz/README.md#appointed-access-levels)). Design: [auth_sdk decision 0002](../docs/decisions/0002-one-admin-appoints-access-levels.md) items 4 and 5.
