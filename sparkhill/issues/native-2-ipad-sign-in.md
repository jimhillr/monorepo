---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel native apps / Phase 2: tablets"
order: 50
added: 2026-12-30
---

Let someone sign in to Blue Eel on an iPad ([decision 0009](../docs/decisions/0009-native-apps.md)). Today the app says sign-in didn't finish (`not_on_ipad_yet`, `../blue_eel/src/native/sign_in.rs`): iPadOS stops an app that isn't on screen, so `auth_sdk`'s `native::loopback` might never hear the browser's answer. Register a custom scheme in `../blue_eel/ios/Info.plist`, take the address iPadOS opens the app with (tao's `Event::Opened`, as [Cahokia's app](../../cahokia/mobile/src/auth.rs) does), and finish as a computer does (`auth_sdk`'s `native`). Share what it can with [Android's](native-2-android-sign-in.md), which uses the same address: reuse its code, and add no second address for the iPad. That address on Blue Eel's Auth0 application (`installed_too`, `infra/src/constructs.rs`) is a credential change for Jim. Also check on an iPad, and fix, what only a signed-in person can reach: saving a copy of their data, and choosing a signed consent form's file. Add sign-in to `../blue_eel/tests/ipad`. Needed before a release.
