---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel reliability"
added: 2026-12-30
---

A Blue Eel browser test that starts the real API can fail now and then with "Address already in use" (seen 2026-12-30 in `session-progress.spec.ts`; 466 others passed). `freePorts` in [manage-worker.ts](../blue_eel/e2e/manage-worker.ts) finds two free ports, closes them, then starts `wrangler dev`, so another test can take one in between. When `wrangler dev` stops with that message, `ManageWorker.start` should pick new ports and start again, at most three times. Any other failure still fails at once. $0, under one session.
