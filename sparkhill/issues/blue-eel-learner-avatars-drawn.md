---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 1: adults and learners"
order: 30
added: 2026-12-13
---

The ten learner pictures (`sparkhill/tracing/src/avatars.rs`) are emoji today, so they look different on every device and the eel is drawn as a snake. Draw them as SVGs in the jimhillr icon style (`design_system/icons`), used by both the management app's My learners page and Blue Eel's pair prompt. Then, on a paired tablet with more than one paired learner, open Blue Eel on a screen of their pictures to tap (decision 0006 item 1), read from the `blueeel.paired.<learner>` keys `src/pairing.rs` writes, instead of only right after pairing.
