---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-29
---

Look up each club's play-by-play page address again before the 2027 season, and fill the 2026 gaps while there. Clubs name these pages by hand, each its own way, so `web/src/play_by_play.rs` holds only addresses seen on 2026 pages; any other season, the playoffs and the gaps go to NFL.com, which works but isn't the first choice (BEAR-028). The gaps are the Giants and Commanders (no usable address found), home games of the Chiefs, Chargers, Dolphins and Raiders, and away games of the Eagles, Steelers and Buccaneers. The addresses came from a web search on 2026-12-29, not from opening the pages. Look by hand or with a search, never with a job that reads the clubs' sites or NFL.com, whose terms rule that out ([decision 0015](../docs/decisions/0015-live-data-apart-from-the-simulation.md)). Done when each club has its address for home and away games of the season to come, or a note that it has none.
