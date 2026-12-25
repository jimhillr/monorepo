---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Operate 0002 / Phase 2: GitHub Mobile paging"
order: 5
added: 2026-12-25
---

Design how alarms reach Jim, before any paging is built. Jim, 2026-12-24: "we should design a system for high priority pages, but nothing right now is high priority. We likely need to design a system for high priority 24/7 pages, low priority 9-5 M-F pages, and warnings (just lights in pane)." So three levels: high priority pages at any hour, low priority pages Monday to Friday 9 to 5, and warnings that are only lights on pane. Everything is a warning today. Write it as an operate decision that amends [0002](../decisions/0002-observability.md) (which has two urgencies and pages through GitHub Mobile) and says how a page reaches Jim, what moves a check up a level, and how a page repeats and ends; check the channel again against Jim's rules since then (GitHub only as a forge, no mail to a personal inbox). A check's level is set in the product, next to the check, never in operate or pane ([planes](../../../standards/docs/planes.md), rule 5). Then update the [watchdog](operate-phase-1-watchdog-worker.md), [GitHub Mobile paging](operate-phase-2-github-mobile-paging.md) and [multi-forge pager](operate-multi-forge-pager.md) to-dos. The first check to give a level is Bear Down live's `problems` list (`bear_down/live/src/watch.rs`), a light on pane that nothing keeps a history of.
