---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-26
---

Remove `forget_replies` and `REPLIES` from `live/src/glue.rs`. They delete the real replies the `Scoreboard` kept on Friday 2026-12-25 and cost one storage read a poll. They have done their work at the first poll after the deploy that brought them (at most 6 hours later), so any later change to `bear_down/live` can take them out. Then drop the last sentence of BEAR-T14's mitigation in `docs/threat.toml` too.
