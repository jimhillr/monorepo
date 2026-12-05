---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

`cahokia/README.md` still carries the Dioxus workspace template under Development, Platform crates, Shared UI crate and Serving Your App: it describes `your_project/`, a `views/blog.rs` at `/blog/:id` and a `navbar.rs` that don't exist, and says 'The UI starts out exactly the same on all platforms'. Replace those sections with a short, true map of the crates (core, ui, web, desktop, mobile, cloudflare) and point to CONTRIBUTING.md for `dx serve`. Found by the [requirements-reality audit](../docs/audits/2026-12-05-cahokia-requirements-reality.md#smaller-notes).
