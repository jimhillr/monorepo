---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Infrastructure as code / Phase 5: GitLab"
order: 10
added: 2026-11-28
---

Jim, 2026-11-28: "we should backlog some todos to get those gitlab settings under IaC." Add a `gitlab` stack to `infra` (`src/stacks/gitlab.rs`, terrars bindings for the gitlabhq/gitlab provider pinned to one release, generated only for the resource types used, decision 0007). It imports, never creates or destroys, `jim.hill.r/monorepo` with `gitlab_project` (forge-sandbox and forge-ci are deleted), and manages the settings Jim set by hand: merge method `ff`, squash `always`, squash commit template `%{title} (%{local_reference})` (decision 0001 point 7, conformance case 12), "Pipelines must succeed" on with skipped pipelines not counting, an empty CI config path (the repo's own `.gitlab-ci.yml`, forge decision 0012), the minimum role for pipeline variables at Maintainer, visibility, and `gitlab_branch_protection` on `main` (Maintainers push and merge, no force push). Git LFS stays off (`lfs_enabled = false`, forge decision 0021): the gate keeps it off today (`forge/merger/src/gitlab_settings.rs`), so move it here and delete that. Settle first how to keep `gitlab_project`'s `runners_token` out of state: the provider marks it sensitive and GitLab returns it to a Maintainer, so IAC-002 would fail the plan unless runner registration tokens are turned off for the project. Unit tests assert each value, the same as the github stack's tests. Conformance cases 1, 2, 4 and 12 stay as the behavior checks.
