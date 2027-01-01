---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 22
added: 2026-12-24
---

Phase 1 of [deploy decision 0005](../docs/decisions/0005-safe-to-deliver.md), items 1 and 2. It does not wait for the rest of the epic: a tab that is open while a deploy switches versions can ask the new version for the old version's hashed files today. In the shared deploy tasks for Workers with static assets (`standards/tasks/cloudflare-worker-assets.toml`) and for Pages sites, fetch the previous delivered version's hashed files (from the live host, by the file list the previous deploy wrote beside `/version.json`) and upload them beside the new build's; never overwrite a file of the new build, and drop files older than the previous version. In the shared app code, when a part fails to load, read `/version.json` and reload once if the build differs. Start with Blue Eel, whose code loads in parts. Done when an e2e test loads a page from build N, deploys N+1 to a local Worker, then loads a late part and an old hashed file without an error, and a page two builds old reloads itself once.

Seen on a real deploy, 2026-12-31: for up to two minutes after [Blue Eel went live](https://github.com/jimhillr/monorepo/actions/runs/52990443030/job/164074378148), some fresh browsers got the new page but the app never started, and one waited 90 seconds for a part that never came. The likely cause is the other direction of the same problem: a new page asked a server still on the old version for a new hashed file (3 of 30 answers in the [versions trial](../docs/research/2026-12-worker-versions-trial.md)). Carrying the previous files doesn't help there, since the old version can't hold the new ones, so the app also has to try a failed file again after a few seconds, the main wasm included, before it reloads. The deploy's own browser tests now run a failed test again when the old version was still answering (`cd evals` in `mise-projects.yml`), so this no longer turns a deploy red; a notice on the run says how often and how long the old version answered.