---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Every game's vote box is a group labelled "Does this verdict look right?" with buttons "Yes", "No" and "Confusing", so a screen reader user hears 14 identical groups and can't tell which game a button votes on (WEB-204). Label each group with the game, for example "Does the verdict on Seahawks at 49ers look right?", or point `aria-describedby` at the matchup, and assert it in `votes.spec.ts`. Keep it in mind for QuickVote ([user-feedback-phase-7-quickvote.md](user-feedback-phase-7-quickvote.md)). Found by the [live-ux audit](../docs/audits/2026-11-29-bear_down-live-ux.md).
