---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Stance rule 8 says a token is never passed on a command line, but 9 calls in 5 files put one in `curl` arguments, where any process on the runner can read it: `.github/workflows/all-retire-resources.yml` (2), `forge/ci/gitlab/bootstrap.yml` (2), `standards/scripts/free-tiers.sh` (2) and `tofu_state/scripts/{origin,smoke}.sh` (3). Nothing checks the rule. Pass headers on stdin with `curl -K -`, as `chores creds` does, or port the calls into `chores`, and add a check that fails on a token variable inside a curl `-H` or `-u` argument. This matters most before any job runs on Flux. Report: [secrets/docs/audits/2026-11-29-secrets-decision-drift.md](../audits/2026-11-29-secrets-decision-drift.md#5-tokens-on-command-lines).

Fix only `forge/ci/gitlab/bootstrap.yml` and the two `tofu_state` scripts, and add the check. The [retire job's](../../../operate/issues/jobs-retire-resources.md) go away with it, and [one in `free-tiers.sh`](../../../standards/issues/free-tiers-drop-usage.md) with its unused `usage` command.
