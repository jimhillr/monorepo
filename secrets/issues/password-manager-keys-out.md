---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

Rule 15 ([secrets/AGENTS.md](../AGENTS.md), Jim 2026-12-07) says a key lives only in its target secret, and Bitwarden holds only account recovery material ([docs/vault/](../docs/vault/README.md), Jim 2026-12-08). Older runbooks still tell Jim to keep keys in his password manager: [github-apps.md](../../forge/docs/runbooks/github-apps.md) (the agent key `AGENT_KEY`, the gate and reviewer webhook secrets), [jimhillr-environment.md](../../forge/docs/runbooks/jimhillr-environment.md) (the agent key), [reviewer-app-webhook.md](../../standards/docs/runbooks/reviewer-app-webhook.md) (the reviewer webhook secret) and [android-release-key.md](../../standards/docs/runbooks/android-release-key.md) (the keystore and its password). Rewrite each so create and paste happen in one step with no other copy, and its "Undo or rotate" makes a lost value easy to replace; the Android key is the hard one, because a new key can't update an installed APK, so ask Jim whether it is the one exception before changing it. Then ask Jim to delete the matching items from Bitwarden.
