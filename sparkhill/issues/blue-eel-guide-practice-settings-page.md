---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Correct what [Using Blue Eel](../docs/user/blue-eel.md) says about Practice settings, which is a page (`/settings`) and no longer a panel. "Press outside the panel or Escape to close it without saving" does nothing on the live app: say to leave with Back or the left bar. Replace the picture `blue-eel-settings-phone.png`: it shows the **For domain experts** box, which moved to the Practice lab, and lacks Share with an expert and Forget this learner. "Press the **Menu** button (three lines)" (How to move through the levels, and Getting help) is only for a phone: a computer shows the left bar and no button. A guardian's or an expert's left bar has no Practice settings at all (a teacher's does) ([actor.rs](../blue_eel/src/actor.rs)), so say that these steps are for a tablet where nobody is signed in or for a teacher, and that a guardian picks the letters on Start a session. Found by the blueeel actor ([report](../docs/audits/2026-12-24-blueeel-user-docs.md)).
