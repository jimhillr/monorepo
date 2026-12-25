---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-24
---

Finish the gate's commit signing ([forge decision 0022](../docs/decisions/0022-gate-signs-with-one-ssh-key.md)). `SIGN_COMMITS` is `"1"` since 2026-12-25, and GitHub shows the signed sample as Verified. (1) Check that the first signed landing is Verified on both forges with one SHA; on GitLab, read `GET /projects/:id/repository/commits/:sha/signature`. If GitLab refuses it, set `SIGN_COMMITS` back to `"0"`. (2) Delete the forward and its destination from `infra/src/stacks/email_routing.rs`, now that both forges have confirmed the address, and update `standards/docs/email.md` and the `email-routing-no-forwarding` settings check. Then [require-signed-main.md](require-signed-main.md).
