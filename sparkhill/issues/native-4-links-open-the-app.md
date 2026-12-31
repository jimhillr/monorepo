---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel native apps / Phase 4: after release"
order: 120
added: 2026-12-29
---

Open Blue Eel's own links in the native app when it is installed ([decision 0009](../docs/decisions/0009-native-apps.md), "What differs, and why"): invitations, a teacher's claim code, setup links and private help links. Apple's universal links and Android's app links need the store's app identifier in a file on blue-eel.jimhillr.com, so this waits for the first release. Without the app, the links keep opening the website. Then bring a sign-in back by such a link too, in place of `com.jimhillr.ajm4nd0cm://callback` (`../blue_eel/src/native/app_link.rs`): only the real app can open it, so no other app can take the answer or stand in for ours. That is another credential change for Jim.
