---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

The win banner should show for three days after the team's game (BEAR-023) but counts from the league's latest game: `latest_gameday` in [gameday.rs](../core/src/gameday.rs) is filled from the guide's `latest_game` in both [web/src/gameday.rs](../web/src/gameday.rs) and [prerender.rs](../cli/src/prerender.rs). A Bears win on Friday Dec 25 would still lead the page on Wednesday Dec 30, because Monday's game restarts the count. Put the game's day in `banner` ([rooting-json.md](../docs/rooting-json.md)) and count from it. `a_win_banner_shows_for_a_few_days_then_the_next_game` missed this because its latest game is the team's own; add a later game between other teams. While there, say "half a game ahead" instead of "0.5 games ahead" in [banner.rs](../cli/src/banner.rs). Found by the [2026-12-24 audit](../docs/audits/2026-12-24-bear_down-requirements-reality.md).
