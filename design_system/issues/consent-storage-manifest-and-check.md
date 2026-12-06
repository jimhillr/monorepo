---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Consent / Phase 1: manifest and check"
order: 10
added: 2026-12-05
---

Define the `docs/privacy.toml` manifest (key or host, storage kind, set by, purpose from the closed list, lifetime, leaves the device, why, optional `exempt = "aggregate"`) and add `chores consent check` to the audit: it fails when a web app's Rust or HTML calls a storage API with a key, or its CSP allows a third-party host, that the manifest doesn't list. Write a manifest for every web app from [the inventory](../docs/privacy/inventory.md). Done when the audit runs the check and every web app passes. [Decision 0001](../docs/decisions/0001-privacy-and-consent.md) points 1, 3 and 4.
