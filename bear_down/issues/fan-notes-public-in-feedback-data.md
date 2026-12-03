---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

Stop publishing fans' free-text notes to the public `feedback-data` branch. `standards/scripts/feedback.sh` copies each `note` verbatim into `bear_down/<season>-week-<nn>.jsonl` and quotes it under "## Notes" in the week's `.md`, and the repo is public, so the first note a fan writes is published in git history for good, with no way to take it back. The telemetry Worker only masks emails and phone numbers (`telemetry/src/event.rs` `clean`); names, addresses, handles and anything else a fan types get through. That breaks rule 1 of `standards/docs/security.md` (no non-public data on a public surface) and the user feedback plan's "Raw text stays private ... The repo gets only aggregates" (standards/docs/plans/2026-11-user-feedback.md). No note has been stored yet (week 12 has 0 notes), so fixing it now costs nothing. Until Phase 7 moves votes to bear_down's own private tables (`user-feedback-phase-7-quickvote.md`), drop `note` from the `query` output and the summary (keep only the per-arm note count), and have a test in `standards/tests/feedback.test.sh` assert no note text reaches the files. Notes stay readable in Analytics Engine (about 90 days) for Jim. See the [risk audit](../docs/audits/2026-11-29-risk-risk.md), finding 1.
