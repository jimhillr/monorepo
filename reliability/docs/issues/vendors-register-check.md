---
kind: todo
priority: priority
tags: [agent-generated]
epic: "reliability / Phase 1: register and classes"
order: 10
added: 2026-11-29
---

Add `chores vendors check` (REL-101): move the summary table of reliability/docs/vendors.md into `reliability/docs/vendors.toml`, generate the table from it, and fail when a vendor blip in Adopt or Trial in standards/radar/radar.json appears in no row, when a row lacks a port, a shape or any of its three seats, or when a seat marked `ready` has no conformance record. Run it from the audit. Why: the register is the standard's source of truth and must not drift from the tech radar.
