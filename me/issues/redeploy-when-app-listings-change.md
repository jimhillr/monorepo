---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

The home page's projects section is built from every product's `docs/public.toml` and `docs/favicon.svg` ([content format](../docs/content-format.md)), but CI only rebuilds and deploys `me` when a file under `me/` changes. So a product moving from preview to live, or a new icon, shows on the site only at the next `me` change. Make the deploy also run for `me` when any `*/docs/public.toml`, `*/docs/favicon*.svg` or `*/docs/project.toml` changes (the same trigger the public jimhillr site will need), or redeploy `me` nightly.
