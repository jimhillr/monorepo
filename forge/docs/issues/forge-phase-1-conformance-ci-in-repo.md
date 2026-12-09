---
added: 2026-11-28
kind: todo
priority: priority
tags: [agent-generated]
epic: "forge / Phase 1"
---

# Phase 1: conformance cases for CI in the repo (decision 0004)

Add to `forge conformance` (forge decision 0012 moved GitLab CI to the root `.gitlab-ci.yml`):

- Case 13: an MR that edits `forge/ci/gitlab/checks.yml` (for example, deletes every job) still runs main's checks, and its `checks` bridge still runs main's copy.
- Case 14: an MR that touches `forge/**` and is approved only by a product-plane change-reviewer (a collaborator) fails `jimhillr-gate`; the same MR passes after the dev plane's change-reviewer approves.
- Case 15: an MR that edits `.gitlab-ci.yml` and is approved only by a product-plane change-reviewer is not landed by the gate (it is in the `minting` domain).

Case 14 needs a second human GitLab account that is only a collaborator, or a sandbox copy of `standards/reviewers.toml` that gives Jim one cell.
