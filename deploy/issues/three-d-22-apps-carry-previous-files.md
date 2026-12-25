---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 22
added: 2026-12-24
---

Phase 1 of [deploy decision 0005](../docs/decisions/0005-safe-to-deliver.md), items 1 and 2. It does not wait for the rest of the epic: a tab that is open while a deploy switches versions can ask the new version for the old version's hashed files today. In the shared deploy tasks for Workers with static assets (`standards/tasks/cloudflare-worker-assets.toml`) and for Pages sites, fetch the previous delivered version's hashed files (from the live host, by the file list the previous deploy wrote beside `/version.json`) and upload them beside the new build's; never overwrite a file of the new build, and drop files older than the previous version. In the shared app code, when a part fails to load, read `/version.json` and reload once if the build differs. Start with Blue Eel, whose code loads in parts. Done when an e2e test loads a page from build N, deploys N+1 to a local Worker, then loads a late part and an old hashed file without an error, and a page two builds old reloads itself once.
