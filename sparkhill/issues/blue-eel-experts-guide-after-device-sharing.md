---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Take out of the [experts' guide](../docs/user/experts.md) what the app no longer has, and correct the rest. After the consent form steps it still describes "the older list", learners shown as a code such as `9f86-d081`, with **Show drawings**, **Hide this learner** and **Yes, hide**. None of those is in the app: device sharing was retired on 2026-12-22, and [learners/view.rs](../blue_eel/src/experts/learners/view.rs) shows only learners a guardian shared, by nickname, with **Open** and **Stop following**. Also: "Today there is one level" contradicts the **Tester** level further down; "People and access" is the page the left bar calls **Experts**; "asks for your password every time" should say passkey or password; Ask for help and Send feedback are in the left bar, not "the practice menu". In the app, the Tracings page says "(Settings, Check: compare)" but Check is in the Practice lab ([tracings/view.rs](../blue_eel/src/experts/tracings/view.rs)). Write "practice", as US English does, in the guide and in [questions/view.rs](../blue_eel/src/experts/questions/view.rs). Found by the blueeel actor ([report](../docs/audits/2026-12-24-blueeel-user-docs.md)).
