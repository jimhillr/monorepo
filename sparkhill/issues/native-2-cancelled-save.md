---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel native apps / Phase 2: tablets"
order: 47
added: 2027-01-01
---

Say nothing when someone changes their mind about saving a file on a tablet. On an iPad or an Android tablet, closing the system's save screen without saving shows "The file couldn't be saved on this device. Try again, or on another one.", as if something broke. The page gets the same empty answer for both: let `save` in `blue_eel/src/native/run.js` tell the two apart, and have the account page and the consent form (`components/learner_data.rs`, `components/grants.rs`) show the message only when saving failed. The iPad's test (`tests/ipad/signed_in.rs`) waits for that message after Cancel, so change it too.
