---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Jim's rule is Rust only, no Python anywhere, yet tooling still runs Python in about a dozen places: `forge/ci/audit_scope.py` and its test, `forge/ci/gate.py` and its test (its port is already in [chores ci-lint](../forge/docs/issues/forge-phase-1-chores-ci-lint.md)), the inline generator that writes the GitLab child pipeline in `forge/ci/gitlab/checks.yml` (line 123) and three inline scripts in `forge/ci/gitlab/bootstrap.yml`, inline Python in `standards/scripts/resources.sh` (line 60) and `standards/scripts/downloads.sh` (line 31), a `shell: python3` step in `.github/workflows/mise-projects.yml` (line 136), `python3 -m http.server` in `design_system/preview/mise.toml`, and `docs/reviews/demo-recorder/tts/kokoro_tts.py`. Nothing tracks the rest. Add a QUAL-404-style shrinking list for Python with an audit check (unless the open no-Python check already covers it), then port audit_scope and the pipeline generator into `chores` first, since every MR pipeline runs them. Evidence: [tooling pattern-drift report](../standards/docs/audits/2026-11-29-tooling-pattern-drift.md), finding 6.
