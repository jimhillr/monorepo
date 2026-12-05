---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-05
---

Replace the credit window check's five-hour burst rule ([decision 0013](../docs/decisions/0013-credit-window-scheduler.md), [scheduled task prompt](../docs/scheduled-tasks/credit-window.md)) with a simpler weekly pacing system. Jim, 2026-12-05: "Lets build a pacing system that uses up our weekly credits in about 6 days. I wouldn't worry too much about the hourly credits. With the goal being a 50/50 split between product work and other work." Target: seven-day utilization follows a straight line to 100% about 6 days after the weekly reset (pace = days elapsed / 6). The hourly check starts threads when the week is behind that line and holds when ahead, treating the five-hour window only as a hard stop when it runs out. Thread picks keep half the work on products (chores next-task --working). Update decision 0013 and the prompt doc, recreate the scheduled task, and leave out the actor change from closed [PR 1139](https://github.com/jimhillr/monorepo/pull/1139). Start only after the burn-down of open threads (Jim, 2026-12-05: "No new work until all are closed"). The scheduled task trig_01Mf82qfihmD7Zz2A2nDo4mN is disabled until then.
