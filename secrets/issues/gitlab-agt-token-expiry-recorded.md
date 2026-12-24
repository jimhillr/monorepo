---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

The live `GITLAB_AGT_TOKEN` expires 2027-02-28 (read 2026-12-23 from the `expires_at` that secret management's `POST /mint` returns for gitlab.com). [secret-rotation.md](../../standards/docs/secret-rotation.md) and its [runbook](../../forge/docs/runbooks/gitlab-service-accounts.md) say it expires after 30 days, and the `rotate-gitlab-agt-token` check in [settings.toml](../../standards/settings.toml) wants one made within 30 days. No file records the real date, and the digest that reminded Jim was retired 2026-12-15. Ask Jim whether to keep the 30-day rule and renew the token, or accept the longer life, then make the row, runbook and check agree and write the expiry date in the row. When it ends, relay clones and fetches (`FORGE_FETCH = "gitlab"`), GitLab copies of pushes and session GitLab tokens stop, so it must be renewed before 2027-02-28. Then close or update the [human task](../../forge/docs/issues/human/gitlab-service-accounts.md), still open although the token is in use. [report](../docs/audits/2026-12-23-secrets-decision-drift.md#2-the-gitlab-agent-tokens-documented-expiry-is-wrong).
