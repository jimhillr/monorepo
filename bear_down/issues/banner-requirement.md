---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

The celebration banner ('Bears win! Chicago 39, Lions 35.' with up to two notes, `cli/src/banner.rs`, documented in `docs/rooting-json.md` and the user guide) is shipped and well tested, but no requirement in `docs/requirements.md` covers it, so its tests count toward no requirement and a regression wouldn't show on the badge. Draft a could or should requirement with its accept line from `rooting-json.md`'s rules (only after a win, the notes' order, any team), point the `banner` tests at it in `evals.toml`, and leave it for Jim to approve. Found by the [requirements-reality audit](../docs/audits/2026-12-05-bear_down-requirements-reality.md#6-the-celebration-banner-has-no-requirement).

Jim (2026-12-22): yes, add it as a **should** requirement. His choice is the approval of the requirement's strength; the PR still needs his normal Approve.
