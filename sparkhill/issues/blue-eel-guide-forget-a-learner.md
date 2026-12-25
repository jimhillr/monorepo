---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Rewrite "How to forget a learner on this device" in [Using Blue Eel](../docs/user/blue-eel.md#how-to-forget-a-learner-on-this-device) to match [forget.rs](../blue_eel/src/forget.rs). It says sharing stops first, everything shared is deleted, and nothing is forgotten while Blue Eel can't reach its server. That was the device sharing retired on 2026-12-22: Forget now only clears this browser, makes no server call and works offline (checked on the live app), so a parent who relies on it to stop a share is wrong. Send them to **Stop sharing** and **Data** instead. In the list of what the device keeps, take out the "sharing key", and add the private links under **Your questions** and an expert's hidden Start here. Under "How to see, save or delete a learner's data", drop "nobody until sharing asks guardians first": it already does. Found by the blueeel actor ([report](../docs/audits/2026-12-24-blueeel-user-docs.md)).
