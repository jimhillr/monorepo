---
kind: todo
priority: priority
added: 2026-11-28
runbook: forge/ci/README.md
---

# Paste the frozen CI bootstrap into forge-ci, once

- Owner: Jim
- Added: 2026-11-28 (forge decision 0004)
- Priority: high. It's the only CI paste: the bootstrap works before and after the decision 0004 MR merges, and after it CI changes are normal MRs.
- Requirement:
  - Open `jim.hill.r/forge-ci`, then `monorepo-gitlab-ci.yml`, then Edit.
  - Replace the whole file with `forge/ci/gitlab/bootstrap.yml` from monorepo main, and commit to main.
  - Nothing else changes: the monorepo still points at `monorepo-gitlab-ci.yml@jim.hill.r/forge-ci`, and `GATE_READ_TOKEN` stays as it is.
  - Undo, if pipelines break: in forge-ci, open the commit and tap Revert.
- Why it can't be automated: forge-ci is the trust root that keeps agents from changing their own gate, so agent tokens can't write there on purpose (conformance case 4). This file should only change again if the bootstrap itself changes, which needs a new decision.
- Runbook: [forge/ci/README.md](../../../ci/README.md)
