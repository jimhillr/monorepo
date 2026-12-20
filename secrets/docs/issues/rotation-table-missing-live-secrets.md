---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

`standards/docs/secret-rotation.md` and `standards/settings.toml` miss secrets in use today: `GITLAB_FORGE_SANDBOX_TOKEN` (cloud environment, expires 2026-12-28) and `GATE_READ_TOKEN` (GitLab CI variable read by `forge/ci/gitlab/bootstrap.yml`) have no row; secret management's `AGENT_KEY` and `GITHUB_APP_KEY` rows promise a settings check "added with the first key", but secret management is live and `settings.toml` has none, nor any entry for secret management's hand-set Worker secrets; and the `GITLAB_MONOREPO_TOKEN` row says it expires after 30 days, while the live token expires 2027-03-31. Add the rows and the settings checks (names only). Report: [secrets/docs/audits/2026-11-29-secrets-decision-drift.md](../audits/2026-11-29-secrets-decision-drift.md#2-the-rotation-table-misses-live-secrets).
