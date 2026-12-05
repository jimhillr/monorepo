---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Cut the compute minutes each GitLab MR pipeline uses in forge/ci/gitlab/checks.yml. Every `.mise` job (audit, gitleaks, deps-and-workflow-audit) runs apt-get with build-essential and libssl-dev and installs mise from mise.run before doing anything, the audit job also installs rustup, the generated per-project jobs do the same again, every job clones with GIT_DEPTH 0, and caches are keyed per job name so no job reuses another's tools. Options: one prebuilt CI image (pinned by digest) with mise, Rust and the apt packages; a shared cache key for .cache/mise and rustup; GIT_DEPTH 0 only where a diff against the base needs it; gitleaks and deps-check on a small image without build tools. Measure before and after with the pipelines API. Found by the cost actor's cost-drift audit of forge ([report](../audits/2026-11-29-cost-cost-drift.md)).
