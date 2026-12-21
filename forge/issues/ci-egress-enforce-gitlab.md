---
kind: todo
priority: priority
tags: [agent-generated]
epic: "CI egress denied by default (forge decision 0020)"
order: 40
added: 2026-12-21
---

Phase 3 of [forge decision 0020](../docs/decisions/0020-ci-egress-denied-by-default.md): run `forge/egress --mode enforce` first in every GitLab job in `forge/ci/gitlab/checks.yml`, including the jobs its `plan` job generates. GitLab.com `saas-linux-*` runners are privileged, so the job container can load nftables rules. Watch GitLab Free's 400 minutes: the guard must stay at a few seconds. Depends on [ci-egress-audit-mode](ci-egress-audit-mode.md). Done when every GitLab job is green under enforce and a test job that calls a PostHog host fails.
