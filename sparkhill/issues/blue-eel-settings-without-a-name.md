---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Stop showing the name Standard to people who never typed one. For a new guest, Practice settings says "Removes Standard's name and practice from this device" with a red **Forget Standard** button, while the header says Guest and the field above says Student. Standard is the internal key (`DEFAULT_LEARNER` in [progress.rs](../blue_eel/src/progress.rs)); keep it in storage and show "this device's practice" instead in [forget_learner.rs](../blue_eel/src/components/forget_learner.rs), its question, both its buttons and what it says afterwards. Hide the section when nothing has been practiced. Found by the [2026-12-24 visit as a newcomer](../docs/audits/2026-12-24-anonymous_visitor-anonymous-visit.md).
