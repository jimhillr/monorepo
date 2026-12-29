---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel native apps / Phase 1: the app, on Linux"
order: 20
added: 2026-12-29
---

Let the native app reach what the website reaches ([decision 0009](../docs/decisions/0009-native-apps.md) item 3). On native, answer `device.js`'s request calls in Rust, so the window's policy still names no website and the API Worker's allowed origins (`LEARNER_ORIGINS`) stay as they are. Allow only Blue Eel's API Worker, its own site (Ask for help and Send feedback post to `/api/support` and `/api/feedback` there, which a window has no address for) and the sign-in, read from `docs/product.toml`. Links that open a tab open the system's browser, and links to send someone use the website's address, not the window's. With no connection, each page that needs one says so and practice carries on. Test it in the window against a local API Worker, and keep the test that practicing makes no network request. Update `docs/threat.toml`.
