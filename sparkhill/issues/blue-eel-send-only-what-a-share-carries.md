---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-27
---

Send a drawing only when a share carries drawings. During a guardian's learner session with any live share, Blue Eel sends each finished tracing whole, the drawing's points included, even when every share on the learner carries progress only ([`practice.rs`](../blue_eel/src/components/practice.rs), `share::tracing_json`): the Worker's answer to Start says only `shares: true`, and the Worker drops what no share carries. It keeps the promise in SPRK-017, but a child's drawing leaves the tablet for nothing. Done when: the answers to Start and to a check say whether a live share carries drawings, Blue Eel leaves the recording out when none does, the Worker accepts a tracing without one, and a test of a progress-only share shows no `path` in any request. Older pages keep sending whole tracings, so the Worker keeps accepting both.
