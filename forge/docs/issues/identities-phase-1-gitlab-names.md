---
added: 2026-11-29
kind: todo
priority: priority
tags: [agent-generated]
epic: "forge / Machine identities"
order: 10
---

# Machine identities phase 1: GitLab work as jimhillr-agt and jimhillr-gate

- Plan: [2026-11-machine-identities.md](../plans/2026-11-machine-identities.md) sections 1, 2.2 and 7
- Needs: Jim's [gitlab-service-accounts](human/gitlab-service-accounts.md) task, and MR !50 merged

- Agents commit as `jimhillr-agt <agt@jimhillr.com>` on every host: set it in the hooks setup (`mise run //:hooks`) and say so in AGENTS.md's agent-commit rule.
- Add the service account usernames GitLab gave to `never` in `standards/reviewers.toml`, `forge/ci/gate.py` and the merger's `is_machine`.
- Check what committer the merge API writes for the gate account. If it isn't `jimhillr-gate <gate@jimhillr.com>`, make the merger build the squash commit itself and fast-forward main (plan section 4).
- Remove `monorepo-agent` from the docs and runbooks once Jim has revoked it.
- Repoint MR !50's merger token docs from `forge-gate-merge` to `jimhillr-gate`: `forge/docs/runbooks/forge-merger-token.md`, `forge/docs/issues/human/forge-merger-token.md`, the `rotate-forge-merge-token` settings check and the `MERGE_TOKEN` row in `standards/docs/secret-rotation.md`.
