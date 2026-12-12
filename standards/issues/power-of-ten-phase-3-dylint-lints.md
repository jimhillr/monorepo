---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Power of 10 / Phase 3: our own lints"
order: 30
added: 2026-12-12
---

Add the `jimhillr_lints` [dylint](https://github.com/trailofbits/dylint) library in `standards/lints/` with its own `[workspace]`, lockfile and dated nightly in `rust-toolchain.toml` (like fuzz crates, FUZZ-003), and two lints: `recursion` (P10-1: direct and mutual recursion inside a crate, from the call graph) and `unbounded_loop` (P10-2: a `loop` or `while` with no exit tied to a counter, deadline or shrinking collection). Each lint has UI tests. Prebuild and sha-pin the library (forge decision 0006), run `cargo dylint` from `chores quality` after clippy and count its findings in the same baseline, declare `cfg(dylint_lib, values(any()))` in each project's `[lints.rust] unexpected_cfgs`, and turn the `// P10-1:` and `// P10-2:` comments into `cfg_attr(dylint_lib = "jimhillr_lints", expect(...))` waivers. Check the library's dependencies with `chores licenses`. Warn for a week first (QUAL-507). [Decision 0042](../docs/decisions/0042-power-of-ten.md), [power-of-ten.md](../docs/power-of-ten.md).
