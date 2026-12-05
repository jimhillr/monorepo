---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Tracing accuracy
order: 10
added: 2026-12-05
---

Turn the table in [the tracing accuracy plan](../docs/plans/2026-12-tracing-accuracy.md) ('What was checked') into Rust tests and a scorecard, for today's check first. (1) In `webapp`, a test module that makes changed copies of every letter's pattern (moved sideways and down, resized, slow wobble plus jitter, every stroke reversed, strokes in reverse order, scrubbed, a stray tap, a lifted pen, wider letter gaps in a word, every other letter) and records which pass. (2) A command in the web app's own crate (a test or a small binary, Rust only) that writes `sparkhill/docs/tracing-scorecard.md`: one row per case with how many of the 52 letters pass and whether they should. (3) Tests that pin today's known weak spots as they are (o and O pass backwards, 24 letters pass with strokes reordered, scrubbing passes) so the later phases show the change, and add the should-pass cases as SPRK-003 evals only once a check meets them. Seeds are fixed so the scorecard is the same on every run. The scratch prototype that made the plan's numbers is in the project files folder under `sparkhill/tracing-lab-2026-12/`; it is a guide, not code to keep.
