---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-21
---

PR 1787 (Dec 20) put an unquoted `: ` inside a regex in a `.gitlab-ci.yml` rule, so the file stopped being valid YAML. Every gate push to main after that made a failed GitLab pipeline with no jobs (87 by Dec 21 21:50 UTC), and every GitLab MR pipeline failed too, while GitHub CI stayed green. Nothing noticed for a day. Add a check, in the PR checks on both forges, that parses `.gitlab-ci.yml` and `forge/ci/gitlab/*.yml` as YAML (Rust, `serde_yaml`), and have it run on any change to those paths. Optional second step: call GitLab's `POST /projects/:id/ci/lint` from the gate's GitLab token before landing a change to them. $0.
