---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Infrastructure as code / Phase 5: GitLab"
order: 10
added: 2026-11-28
---

Jim, 2026-11-28: "we should backlog some todos to get those gitlab settings under IaC." Add a `gitlab` stack to `infra` (`src/stacks/gitlab.rs`, terrars bindings for the gitlabhq/gitlab provider pinned to one release, generated only for the resource types used, decision 0007). It imports, never creates or destroys, `jim.hill.r/monorepo`, `jim.hill.r/forge-sandbox` and `jim.hill.r/forge-ci` with `gitlab_project`, and manages the settings Jim set by hand: merge method `ff`, squash `always`, squash commit template `%{title} (%{local_reference})` (decision 0001 point 7, conformance case 12), "Pipelines must succeed" on with skipped pipelines not counting, the CI config path `gitlab-ci.yml@jim.hill.r/forge-ci` on forge-sandbox, the minimum role for pipeline variables at Maintainer, visibility, and `gitlab_branch_protection` on `main` (Maintainers push and merge, no force push). Unit tests assert each value, the same as the github stack's tests. Conformance cases 1, 2, 4 and 12 stay as the behaviour checks.
