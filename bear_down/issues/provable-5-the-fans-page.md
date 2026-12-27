---
kind: todo
priority: priority
tags: [agent-generated]
epic: Provable picks
order: 50
blocked_by: [bear_down/issues/provable-4-the-list-on-picks.md]
added: 2026-12-27
---

[How we pick a side](../docs/user/how-we-pick.md) and [its proof](../docs/user/how-we-pick-proof.md) are on the site as a proposal, with a note that today's picks don't work this way yet. When Picks shows the proven sides (provable-4), take out both notes, put the counts of provable-3 in place of the trial's, and section 9 of the proof where it no longer holds, and link the page from Picks and How it works. Bring the How it works page, `llms.txt` and the [rooting guide](../docs/user/rooting-guide.md) in line: they say that win chances come from betting lines, and Jim wants none in a pick (2026-12-27). Give the page its own "Disagree? Tell us why" box that asks which numbered point the fan disagrees with: a new topic in `FEEDBACK_CONFIG` (`live/src/fans.rs`), with `docs/privacy.toml` and `docs/threat.toml`. Until then it sends fans to the box on Picks. Never a link to GitHub, no betting lines, and both pages say first that a pick is who we want to win.
