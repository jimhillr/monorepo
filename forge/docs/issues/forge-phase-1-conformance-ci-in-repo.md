---
added: 2026-11-28
kind: todo
priority: priority
tags: [agent-generated]
epic: "forge / Phase 1"
---

# Phase 1: conformance cases for CI in the repo (decision 0004)

Add to `forge conformance` once the bootstrap is in forge-ci:

- Case 13: an MR that edits `forge/ci/gitlab/checks.yml` (for example, deletes every job) still runs main's checks, and its pipeline still has `jimhillr-gate`.
- Case 14: an MR that touches `forge/**` and is approved only by a product-plane change-reviewer (a collaborator) fails `jimhillr-gate`; the same MR passes after the dev plane's change-reviewer approves.
- Case 11 (host config matches the rendered one) compares forge-ci's `monorepo-gitlab-ci.yml` with `forge/ci/gitlab/bootstrap.yml`, so a forgotten paste shows up.

Case 14 needs a second human GitLab account that is only a collaborator, or a sandbox copy of `standards/reviewers.toml` that gives Jim one cell.
