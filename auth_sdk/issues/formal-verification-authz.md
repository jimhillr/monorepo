---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Formal verification / Phase 2: 5% of every risk-critical crate"
order: 20
added: 2026-12-19
---

Bring `authz` to its 5% floor ([formal-verification.md](../../standards/docs/formal-verification.md) FV-002): about 18 of its 343 non-test functions on passing Kani harnesses in `authz/src/verification.rs` (2 today: `is_name`, `is_object_id`). FV-003 first: prove the access check itself, that `Authorizer::check` returns `true` only when a chain of relations in the schema reaches a stored relationship for that subject, and that a relation name is never accepted as a permission, over a small symbolic schema (two types, three members) and up to three relationships. Then `is_type_name`, `Relationship::new` and `GrantPath::parse` (no path escapes its folder), the `levels` rules (`admin` and `tester` are never levels) and the `seal` checks. Keep each harness under 2 minutes (FV-005): concrete names where the proof is not about them, byte-level helpers where `str` searching is too slow. Break the code once per harness to see it fail.
