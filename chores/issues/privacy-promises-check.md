---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Self-serve deletion (risk 0004)"
order: 70
added: 2026-12-23
---

Add `chores privacy check` ([standards/docs/privacy-promises.md](../../standards/docs/privacy-promises.md), PRIV-101, PRIV-102, PRIV-304, PRIV-403): read each app's `docs/privacy.toml` and fail an app with sign-in or server-side personal data that has no `[rights]` entries for delete account, delete data and export (each naming its route or component), warn on a browser-only app without the device-data button, and fail a policy or notice sentence tagged as a promise that names no feature. Add `[rights]` and `[[kept_after_delete]]` to the `privacy.toml` format in design_system decision 0001's docs, and register the subcommand in its own module.
