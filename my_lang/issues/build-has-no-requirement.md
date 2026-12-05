---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`my_lang build` and the AOT compiler (`src/aot.rs`) are shipped and documented in the README and the user guide, but no requirement covers them and no eval runs `tests/aot_tests.rs` or the `build_*` tests in `tests/cli_tests.rs`, so a broken `build` leaves every verdict unchanged. Draft LANG-005 "A program builds into an executable that prints main's answer" (should) in `docs/requirements.md`: the executable prints `main`'s result and a newline and exits 0; `build` names it after the source without `-o`; a `main` with parameters, a missing `main` and a parse error are errors; no object file is left behind. Add `cargo` evals for `executable_`, `build_` and `object_file_` and one `tests/cmd/LANG-005-*` transcript; the requirement needs Jim's yes on the PR. Found by the [requirements-reality audit](../docs/audits/2026-11-29-small_products-requirements-reality.md).
