---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-06
---

Add `chores forge minutes`: this month's GitLab CI minutes for jim.hill.r/monorepo, so an agent can tell whether it may open a GitLab MR (under 300 of the free 400, rule under "One forge per pull request" in [pull-requests.md](../../../standards/docs/pull-requests.md)). The agent's token can't read the namespace's usage (GraphQL `ciMinutesUsage` answers empty for jimhillr-agt, and only Jim sees the usage page), so add up `duration` of every job on a shared runner in pipelines created since the 1st (pipelines API, then each pipeline's jobs and bridges' child pipelines), times the runner's cost factor (1 for small Linux runners). Print used, left and whether one more MR fits, and exit non-zero at 300. Later the gate could refuse to run GitLab checks past the cap. Measured 2026-12-06: about 1 minute used since Dec 1 (two gate jobs), since every push since was `ci.skip`.
