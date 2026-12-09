---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

Port [affected.sh](../scripts/affected.sh) to a `chores affected` command (QUAL-404: no growing shell scripts). It now holds the docs rule (derived `include_str!` readers, `affected-by` files and globs, `--with-docs`), which is easier to test and faster in Rust (one pass over `git grep` instead of one grep per docs file). Keep the flags and JSON output so PR CI, Push Main, the git hooks, `chores main-deploy` and GitLab's checks.yml switch with a one-line change, and move [affected_docs_tests.rs](../../jimhillr/workflow_tests/tests/affected_docs_tests.rs) and the affected cases in deploy_check_tests.rs to unit tests.

Also give it Cargo Anvil's impact modes ([comparison](../docs/research/2026-12-cargo-anvil-compared.md#patterns-for-chores)): compute and write the list to a file, consume a file another job wrote (so the hooks, Push Main and `chores main-deploy` stop recomputing), and off (every project). Widen to every project whenever the base can't be resolved, say so in the run summary, and exit 2 for a misused flag versus 1 for a failed check.
