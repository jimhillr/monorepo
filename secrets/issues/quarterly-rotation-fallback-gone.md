---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-23
---

[secret-rotation.md](../../standards/docs/secret-rotation.md) ("The quarterly run") says Infra Mint starts with `rotate` = `auto`, and that if the run times out Jim can start it by hand with `rotate` = `auto`. [infra-mint.yml](../../.github/workflows/infra-mint.yml) has had no inputs since [decision 0004](../docs/decisions/0004-mint-and-approve-in-pane.md) phase 0: a run started by hand makes only what is missing and fixes scopes, so the written fallback rotates nothing. The next quarterly run is 2027-01-01 14:17 UTC. Say what works now (raise each credential's `generation` in [infra/docs/secrets.toml](../../infra/docs/secrets.toml) by PR), and describe the run as the workflow does. Also drop the sentence, here and in the [user guide](../docs/user/README.md), that the weekly human issues digest raises hand rotations: it was retired 2026-12-15, and [settings-checks-due](../../pane/issues/settings-checks-due.md) is what replaces it. [report](../docs/audits/2026-12-23-secrets-decision-drift.md#1-the-written-fallback-for-a-missed-quarterly-rotation-rotates-nothing).
