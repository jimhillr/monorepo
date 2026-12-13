---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Holidays / Phase 1: date rules"
order: 10
added: 2026-12-12
---

Add `cookbook_core::holidays`: parse the `Date:` grammar (fixed date, nth or last weekday of a month, relative to Western Easter, a table of dates) into a Rust enum and compute a holiday's date in any year with chrono, Easter by the anonymous Gregorian algorithm. Test against the 2026 to 2030 dates in the [holiday overrides plan](../docs/plans/2026-12-holiday-overrides.md) and published Easter dates. Waits for Jim's approval of [decision 0001](../docs/decisions/0001-holidays-are-dated-overrides.md).
