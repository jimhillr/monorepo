---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Replace `blueeel/tests/integration_tests.rs` with tests that check what the app renders. All 8 tests read source files as text (`Cargo.toml` contains `dioxus`, `main.rs` contains `fn App()` and `blue eel`, `README.md` mentions Dioxus, `.gitignore` has `/target`), so they pass whatever the page shows: delete the About section or break the nav and they stay green, and a comment saying "blue eel" keeps them green with no page at all. Render `App` with `dioxus-ssr` 0.6 (a dev-dependency; the audit did this in a scratch crate and it renders) and assert the headings, the two in-page links reaching `#about` and `#lessons`, and the outside links. See `standards/docs/testing.md`. Skip it if `decide-blueeel-future.md` retires the project. [report](../docs/audits/2026-11-29-blueeel-requirements-reality.md).
