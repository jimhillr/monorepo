---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Clear out `forge/docs/issues/human/`. Human tasks belong in the root `issues/human/` (AGENTS.md); the issue list doesn't read this folder, so Jim never sees these ten files, and most look done. For each, check the live state, then delete the file and set its runbook's `Status` to done, or move it to `issues/human/` with a `HUM-` ID (`chores new-human-task`) if something is left. Likely done: [github-apps](../docs/issues/human/github-apps.md), [forge-merger-token](../docs/issues/human/forge-merger-token.md), [gitlab-service-accounts](../docs/issues/human/gitlab-service-accounts.md), [jimhillr-environment](../docs/issues/human/jimhillr-environment.md), [claude-environment-without-connector](../docs/issues/human/claude-environment-without-connector.md), [r2-enable-and-billing-alert](../docs/issues/human/r2-enable-and-billing-alert.md). Check first that the leaked `monorepo-agent` GitLab token really is revoked ([rotate-gitlab-monorepo-token](../docs/issues/human/rotate-gitlab-monorepo-token.md)): it was set to live until 2027-03-31, and no file records the revocation. [squash-merge-settings](../docs/issues/human/squash-merge-settings.md) and [gitlab-monorepo-import](../docs/issues/human/gitlab-monorepo-import.md) belong to [retire-forge-sandbox-leftovers](retire-forge-sandbox-leftovers.md). $0.
