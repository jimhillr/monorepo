---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The README says chores "never uses the network and never calls GitHub", but `chores creds` posts to the secrets broker through curl (`src/creds.rs:21` and `:147`) and `creds push` pushes to GitHub and GitLab. Say which commands reach the network (only `creds`) and keep the rule for the rest, and fix "the first run compiles it, about a minute" (12 s measured on 2026-11-29). Evidence: [tooling pattern-drift report](../../standards/docs/audits/2026-11-29-tooling-pattern-drift.md), finding 8.
