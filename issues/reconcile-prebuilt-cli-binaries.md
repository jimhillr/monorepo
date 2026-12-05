---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Two directions for how CI gets the admin CLIs disagree. [rust.md](../standards/docs/rust.md#admin-clis) says build with `cargo run` and "never commit or download a prebuilt binary: the audit must run the branch's own code"; the forge plan ports `gate.py` to "a static chores binary ... published as a pinned release asset" ([issue](../forge/docs/issues/forge-phase-1-chores-ci-lint.md)), and the no-Rust-builds-in-CI direction (deploy decision 0003, draft) wants sha-pinned prebuilt tool binaries. Meanwhile GitLab jobs install rustup and build `threat` and `cost` in every MR pipeline (`forge/ci/gitlab/checks.yml` lines 99 to 118) against tight CI minutes. Decide which binaries may be prebuilt (likely the ones a job runs from `main`, such as the gate) and which must build from the branch (the audit's own checks), and rewrite "Built once, reused" to say so. Evidence: [tooling pattern-drift report](../standards/docs/audits/2026-11-29-tooling-pattern-drift.md), finding 7.
