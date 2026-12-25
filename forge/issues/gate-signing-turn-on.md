---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-24
---

Turn on the gate's commit signing ([forge decision 0022](../docs/decisions/0022-gate-signs-with-one-ssh-key.md)) once HUM-ZZFW is done. (1) The merger adds the public key, for signing only, and `jimhillr-gate@jimhillr.com` to its own GitLab account within the hour (`forge/merger/src/gitlab_identity.rs`); Jim clicks the link GitLab mails. Use Jim's account if GitLab refuses. (2) Push the signed sample (`signing.sample` in secret management's `GET /gate`) to a `claude/` branch on both forges and check each shows Verified. (3) Set `SIGN_COMMITS = "1"` in `forge/merger/wrangler.toml`, and check that the next landing is Verified with one SHA on both. (4) Delete the forward and its destination from `infra/src/stacks/email_routing.rs`, and update `standards/docs/email.md` and the `email-routing-no-forwarding` settings check.
