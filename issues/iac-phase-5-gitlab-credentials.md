---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Infrastructure as code / Phase 5: GitLab"
order: 20
added: 2026-11-28
---

Plans and applies for the `gitlab` stack need GitLab credentials that the agent's Developer tokens must not have. Plan with a read-only token (`read_api`, Reporter); apply with a Maintainer token used only by the infra apply job on main, the same split as the two infra GitHub Apps (decision 0007, `infra/README.md` "Minting credentials"). Write the human task (Requirement, Why, runbook, per the human tasks rule) for Jim to create both tokens and add them as protected, masked CI variables. Never manage tokens as resources (`gitlab_project_access_token` would put the value in tf state, which the secrets rule forbids), and add a plan guard that refuses any `gitlab_*_access_token` or `gitlab_*_variable` with a value.
