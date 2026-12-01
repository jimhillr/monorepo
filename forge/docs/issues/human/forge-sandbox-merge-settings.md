---
kind: todo
priority: priority
added: 2026-11-28
runbook: forge/docs/user/README.md
---

# forge-sandbox merge settings only the owner can set

- Owner: Jim
- Status: done 2026-11-28 17:15 UTC. Conformance run r1795886686 confirmed all three.

## Requirement

on GitLab project `jim.hill.r/forge-sandbox`, (1) tick "Pipelines must succeed" and leave "Skipped pipelines are considered successful" unticked (Settings > Merge requests > Merge checks); (2) create a public project `jim.hill.r/forge-ci` with you as the only member, commit `forge/conformance/gitlab-ci.yml` to it as `gitlab-ci.yml`, and set forge-sandbox's "CI/CD configuration file" to `gitlab-ci.yml@jim.hill.r/forge-ci` (Settings > CI/CD > General pipelines); (3) set "Minimum role to use pipeline variables" to Maintainer or No one allowed (Settings > CI/CD > Variables). Unblocks conformance cases 3, 4, 6, 7 and 11.


## Why it can't be automated

the agent's token is Developer on purpose, and these are Maintainer or Owner settings. The suite proves the agent can't change them.


## Runbook

[forge/docs/user/README.md#conformance](../../user/README.md#conformance)
