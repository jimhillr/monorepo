---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-30
---

A change that touches only docs in a project (Markdown under docs/, issues/, README.md, CONTRIBUTING.md) still runs that project's whole `mise run ci`: compile, clippy, tests and Playwright e2e. MR !100 on GitLab (26 audit write-ups, docs only) ran 30 project jobs, including cahokia/web's 14-minute e2e and my_lang's LLVM build, against roughly 400 free GitLab CI minutes a month.

Proposal, not yet built: make `affected.sh --changed-only` (PR CI and the hooks; pushes to main and nightly still check everything) report, per affected project, whether every changed file in it is docs. For a docs-only project, PR CI runs a light `ci:docs` task (the audit's docs checks plus a relative link check, see [docs-only-ci-checks-nothing](docs-only-ci-checks-nothing.md)) instead of `ci` and skips `evals`. This keeps "CI runs only for projects an MR changes": the project still gets a job, just one that fits what changed.

Decide first: which paths count as docs (a `docs/user/` change can be the requirement an eval checks, so `requirements`/`evals.toml` files never count), and whether one list lives in affected.sh or each project's mise.toml. Port the change to Rust (`chores affected`) rather than growing the shell script (QUAL-404). Both forges' CI (forge/ci/gitlab/checks.yml, .github/workflows/pull-request-ci.yml) use the new output.
