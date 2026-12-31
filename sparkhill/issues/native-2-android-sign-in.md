---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel native apps / Phase 2: tablets"
order: 45
added: 2026-12-30
---

Let someone sign in to Blue Eel on an Android tablet ([decision 0009](../docs/decisions/0009-native-apps.md)). Today the app says sign-in didn't finish (`not_on_android_yet`, `../blue_eel/src/native/sign_in.rs`). Open the browser through `../blue_eel/android/MainActivity.kt`, give the manifest an `intent-filter` for a custom scheme, take the answer in `onNewIntent` and hand it to the page as the Back button is (`src/native/run.js`, `src/native/back.rs`), then finish as a computer does (`auth_sdk`'s `native`). [Cahokia's phase 5b](../../cahokia/mobile/issues/native-sign-in-phase-5b-android-callback.md) needs the same; do it once for both. The new address on Blue Eel's Auth0 application (`installed_too`, `infra/src/constructs.rs`) is a credential change for Jim. Also check on Android, and fix, what only a signed-in person can reach: saving a copy of their data, and choosing a signed consent form's file. Add sign-in to `../blue_eel/tests/android_tablet`. Needed before a release.
