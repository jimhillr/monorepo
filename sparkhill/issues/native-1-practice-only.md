---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel native apps / Phase 1: the app, on Linux"
order: 20
added: 2026-12-24
---

Make the native app practice only ([decision 0009](../docs/decisions/0009-native-apps.md) item 3). Under the `native` feature the routes, left bar items, home page section and buttons for accounts, sharing, classes, experts, Ask for help and Send feedback are gone, not just hidden, and the words fit an app (no "in your browser"). Letters, words, capitals, Practice settings and the user guide work with the network off, and the privacy page says what the app keeps and where. Draft its requirement in `docs/requirements.md` (practices offline, no account, no network request, nothing leaves the device) for Jim to approve, and add a test that fails if the app makes any network request.
