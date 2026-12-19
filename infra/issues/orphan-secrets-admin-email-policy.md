---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

When infra adopted the hand-made Access application `jimhillr-secrets admin` (the `secrets_admin` AccessApp, 2026-12-12), its policy moved from the hand-made reusable policy "Allow Jim Hill" (an email include) to the account-member policy every AccessApp gets, so no email address is in git or state. The old policy (ID `5c94c261-fe4a-44dd-a6a5-91c43eacb7d8`) is left in the account, attached to nothing. Once the apply has run and secret management's `/admin/approve` still signs Jim in, list it in `standards/resources.toml` as retired and ask Jim to delete it through the resource sweep's safe deletion order ([resources.md](../../standards/docs/resources.md)); it was made by hand, so IaC doesn't manage it. Check the next All Public Surfaces run shows no Access application made by hand.
