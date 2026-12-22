---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Fan feedback
order: 80
added: 2026-11-27
---

Step 6 of [the fan feedback plan](../docs/plans/2026-11-fan-feedback.md): once the decision point is reached (the end of the 2026 regular season, or earlier if enough fans have written in), write the retro in that plan from the weekly summaries on the `feedback-data` branch (`bear_down/<season>-week-<nn>.md`). Votes were replaced on 2026-12-05 by "Disagree? Tell us why" (one `feedback` event with vote `no` and the reason), so first decide what measures the arms now: for example disagreements per exposure on "doesn't matter" verdicts and on picks in each arm, read with what the reasons say, and Jim's judgment where the numbers are too small. Then say which arm's "doesn't matter" line fans disagreed with less, what the reasons said, and what changes, and update the weekly summary in `standards/scripts/feedback.sh` to name its columns for disagreements. If arm B (0.02 points) wins, open a requirement-only PR changing BEAR-005 for Jim's approval; if arm A wins, retire the A/B split in `bear_down/web/src/feedback.rs` so every fan sees the published line. Exposures stored before 2026-12-08 include one per Bear Down CI run (the Playwright global setup loaded the page with a plain HeadlessChrome user agent and no telemetry stub), so read those weeks' visit counts as inflated. Until the decision point, leave this open: the weekly `telemetry-feedback-export.yml` run keeps the data coming.

Jim (2026-12-22) chose how to measure: disagreements per exposure in each arm, read with what the reasons say; where the numbers are too small to settle it, the retro lays them out and Jim makes the call.
