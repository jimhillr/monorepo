---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Risk rename / Phase 1: the threat project becomes risk"
order: 10
added: 2026-12-12
---

Move the `threat/` project into the risk domain's folder: `threat/model` and `threat/cli` become `risk/model` and `risk/cli` (crate and binary `risk`, so `threat check` becomes `risk check`), with every caller updated: the root `mise.toml` project list, `.github/dependabot.yml`, the workflows that run it (`all-public-surfaces.yml`, `all-security-scans.yml`, `pull-request-ci.yml`, `push-main.yml`, `mise-projects.yml` and the rest from `git grep -il threat -- .github`), `standards/reviewers.toml` and `forge/reviewers.toml` paths, `forge/ci/gate/src/generated.rs`, `genai/model/src/task_model.rs` and the protected paths in `standards/docs/pull-requests.md`. Retire any renamed workflow or check name in `standards/resources.toml` (needs-human). Start only after the open PRs that touch threat files (1454, 1456 and 1458 on 2026-12-12) have landed, so they don't conflict. Jim, 2026-12-12: "Our domain is formally defined as risk, so we can drop threat anywhere in our monorepo." See **Threat** in [the glossary](../standards/docs/glossary.md).
