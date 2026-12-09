---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Fuzz testing / Phase 3: more targets and the audit check"
order: 30
added: 2026-12-09
---

Grow fuzzing past auth_sdk ([fuzzing.md](../docs/fuzzing.md) FUZZ-001, [decision 0041](../docs/decisions/0041-fuzz-testing.md)). Give `chores` a `lib.rs` so a fuzz crate can reach its parsers, then add targets for `issues::parse`, `schedules::sources::parse_doc`, `licenses::spdx::parse` (round trip through a renderer), `forge::http::parse_headers` and `quality::baseline::parse`. Add Cedar policy evaluation in `auth_sdk` once [auth_sdk decision 0003](../../auth_sdk/docs/decisions/0003-cedar-spike.md) lands code. Then add `chores fuzz --check` to the audit: a project with a public function reading outside text or bytes has a `fuzz/` crate or a reason in its `docs/fuzz.toml`; it starts as a warning with a shrinking baseline (QUAL-507). Also add a GitLab scheduled-pipeline job that calls `chores fuzz run`, with its schedule off until [forge decision 0009](../../forge/docs/decisions/0009-private-github.md) moves CI off forge runners.
