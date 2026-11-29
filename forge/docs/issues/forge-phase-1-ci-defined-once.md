---
added: 2026-11-28
kind: todo
priority: backlog
tags: [agent-generated]
epic: "forge / Phase 1"
order: 10
---

# Phase 1: CI defined once, scanning as CI jobs

Move every workflow's logic into `mise` and `chores`, and generate each host's YAML. Replace native scanning with required jobs: gitleaks, Semgrep SAST, osv-scanner, cargo-audit, and Renovate on a weekly schedule within the budgets.

From the inventory ([docs/plans/inventory.md](../plans/inventory.md)):
- Add a root `mise run //:pr-ci` task that wraps the 8 jobs of `pull-request-ci.yml`, so every host runs one command.
- `mise-projects.yml` becomes the template that `chores forge render` expands from `//:affected`.
- `workflow_run` (`pane-redeploy.yml`) becomes a last job in the main and nightly pipelines.
- `.github/dependabot.yml` (34 entries) becomes one `renovate.json`, and `deps-check.sh` checks Renovate coverage instead.
- Render the PR template for GitLab and Forgejo.
- Sub-issues: [forge client](forge-phase-1-forge-client.md), [neutral CI env](forge-phase-1-neutral-ci-env.md), [workflow tests](forge-phase-1-workflow-tests.md).
