---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-22
---

25 local miniflare state files are committed under `telemetry/.wrangler/state/v3/` (SQLite databases with their `-wal` and `-shm` files, 0.3 MB for the largest), found while measuring big files for [forge decision 0021](../../forge/docs/decisions/0021-big-files-in-lfs-on-our-own-store.md). They are local development state that `wrangler dev` rewrites, and may hold test data. Remove them from git, add `.wrangler/` to the root `.gitignore` (the deploy copy `.wrangler.deploy.toml` is already ignored), and check no other project has committed one. Done when `git ls-files | grep .wrangler/` is empty.
