---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

Stop showing Blue Eel's internal learner key to grown-ups. With no student name set, Practice settings' Share with an expert panel says "if one of Blue Eel's experts asks to see Standard's practice": `share_panel.rs` falls back to the progress key, which is `progress::DEFAULT_LEARNER` ("Standard"). A parent reads it as a name they never typed. Fall back to "this learner" (the words the panel's success notice already uses) whenever the learner is the default one, and add a render test for it. [report](../docs/audits/2026-12-19-blueeel-live-ux.md)
