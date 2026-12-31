---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Private GitHub / Phase 5: deploys off runners"
order: 55
added: 2026-12-25
blocked_by: [forge/issues/deploys-4-first-target-from-our-runner.md]
---

Move the rest, one PR per row, once [deploys-4](deploys-4-first-target-from-our-runner.md) has run for a week. Split a row into its own to-do when it is picked up.

| Order | What | Note | Money a month |
| --- | --- | --- | --- |
| 1 | The other private and dev-plane Workers | Same path as the first | $0 to $2 for rows 1 to 3 together |
| 2 | Product Workers and Pages sites | After row 1; not during a Bear Down game. `bear_down/cloudflare` goes last: its `deploy:data` runs the simulator with the token set, 4 to 34 minutes ([measured](../docs/research/2026-12-deploy-builds.md)), so that has to leave the deploy first | above |
| 3 | Workers with a Container, and D1 migrations | An image needs a builder and a registry push; migrations run before the upload | above |
| 4 | `weekly-cd.yml` | Becomes a nightly compare of what is live with `main` ([nightly reconcile](../../deploy/docs/issues/deploy-phase-3-nightly-reconcile.md)). Its run on 1 January must stay a full rebuild: it moves the copyright year on pages built ahead (COPY-103) | $0 |
| 5 | `infra-apply.yml`, `tofu-state-deploy.yml` | OpenTofu as a Container step under the `infra` lease; Jim still approves each apply ([to-do](../../deploy/docs/issues/deploy-phase-3-tofu-dispatch.md)) | under $1 |
| 6 | `infra-mint.yml` | Moves to secret management, Jim approves in pane ([to-do](../../deploy/docs/issues/deploy-phase-4-credential-level.md)) | $0 |

Done when `push-main.yml` and `weekly-cd.yml` have no deploy job and the workflows above are deleted.
