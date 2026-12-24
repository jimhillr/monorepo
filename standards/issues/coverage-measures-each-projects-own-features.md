---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-24
---

[coverage.sh](../scripts/coverage.sh) runs `cargo llvm-cov` with default features, but seven projects' `ci` tasks run `cargo test` with `--all-features` or a named feature, so code and tests behind a feature aren't counted, though [testing.md](../docs/testing.md#code-coverage) says it runs the same tests as `mise run ci`. The clearest case is `auth_sdk/account`, newer than the last run of 2026-12-20: measured by hand on 2026-12-24 it is 0% (0 of 3 lines), and 86.36% (57 of 66) with `--all-features`, so the nightly run will fail on it for no reason. The others are `auth_sdk/access_ui`, `auth_sdk/authz`, `auth_sdk/token_check`, `feedback`, `operate/events/envelope` and `product_db`. Have `coverage.sh run` use the features the project's own test command uses, with a case in [coverage.test.sh](../tests/coverage.test.sh), and measure all seven again before it lands.
