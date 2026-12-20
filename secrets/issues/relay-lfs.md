---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

The relay ([forge decision 0014](../../forge/docs/decisions/0014-app-only-push-through-broker.md)) serves git smart HTTP but not the Git LFS batch API, so a push whose pre-push hook uploads LFS objects fails with "Repository or object not found: .../info/lfs/objects/batch" (seen 2026-12-19 in the first live test). `chores creds push` sets `GIT_LFS_SKIP_PUSH=1` for now, which breaks a branch that adds new LFS objects. Relay `info/lfs/objects/batch` (and the upload/download hrefs it returns) to the branch's forge with its token, limited to this repo, or decide with Jim that agents never add LFS objects. Do it in the forge relay when it moves out of secret management ([forge decision 0015](../../forge/docs/decisions/0015-relay-in-forge.md)).
