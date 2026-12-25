---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

BEAR-001 says the team's own game is always a pick, and two cases on the live site break it. (1) A team certain of the playoffs keeps the "Make the playoffs" tab, which lists "16 games that don't matter to the Bills", their own among them; the Bears get the same page if they win on Friday. BEAR-011 already drops a decided goal in the playoffs. (2) For a team that is out, Picks shows its own game (since 2026-12-24), while Schedule still says its own game "Doesn't matter" (Texans at Eagles). Hide or explain the settled tab in `goals` in [data.rs](../web/src/data.rs), mark a team's own game on Schedule as its own rather than "Doesn't matter", and write both cases into [BEAR-001](../docs/requirements.md) with an eval. Found by the [2026-12-24 audit](../docs/audits/2026-12-24-bear_down-requirements-reality.md).
