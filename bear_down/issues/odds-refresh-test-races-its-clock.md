---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Make "a final in the live feed brings a newer key in, in place" ([odds-api.spec.ts](../web/tests/odds-api.spec.ts)) pass on a busy machine. On 2026-12-24 it failed twice in a cloud sandbox, waiting for the second read of the odds, once in a full run beside other builds and once in 24 repeats just after a cold start; 160 repeats on a quiet machine passed, and 80 on `main`. The likely cause, read from the code and not proven: `refresh_odds` ([main.rs](../web/src/main.rs)) sets its next 5 second timer only after the last one has run, so when the page is slow the test's `fastForward` calls can pass before that timer exists, and the 5 second poll is then too short to reach it. Step the clock inside the poll until the read comes, instead of a fixed number of jumps.
