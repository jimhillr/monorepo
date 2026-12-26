---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Jim's rule is Rust only, no Python anywhere (QUAL-408, 2026-11-29). Python files are tracked in the shrinking list [python-files.toml](../python-files.toml), and the forge CI ones in [forge-port-ci-python-to-rust](../../forge/docs/issues/forge-port-ci-python-to-rust.md). What nothing checks is Python run inline from YAML and shell: a step in `.github/workflows/mise-projects.yml`, `standards/scripts/resources.sh`, `standards/scripts/downloads.sh`, `standards/tests/feedback.test.sh`, and `python3 -m http.server` in `design_system/preview/mise.toml`. Move each into a `chores` command, port `docs/reviews/demo-recorder/tts/kokoro_tts.py` or drop it, and add a QUAL-408 audit line that fails `python3` in tracked YAML, TOML tasks and shell outside the files still listed. Evidence: [tooling pattern-drift report](../docs/audits/2026-11-29-tooling-pattern-drift.md), finding 6.
