---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel native apps / Phase 2: tablets"
order: 50
added: 2026-12-24
---

Build Blue Eel for iPad and run it in a simulator on a GitHub macOS runner ([decision 0009](../docs/decisions/0009-native-apps.md) items 2 and 7), with Xcode 26 or later. iPad only (`UIDeviceFamily` 2; `dx` writes 1 and 2), all orientations and Split View, with the privacy manifest Apple requires. Launch it, trace a letter by touch, restart, check progress, keep a screenshot. Mark the app's file (`blueeel/kept.json`, `../blue_eel/src/native/kept_file.rs`) as excluded from iCloud backup, and check the mark is there after a save: each save makes a new file, so mark its folder (SPRK-006). This is the other half of the exit test, and extends E2E-007, which leaves iOS out: amend [standards decision 0053](../../standards/docs/decisions/0053-e2e-ui-testing.md) in the same PR. Sign-in needs its own way back: an iPad has no loopback listener (`auth_sdk`'s `native::loopback` is for computers), so give Blue Eel's application (`installed_too`, `infra/src/constructs.rs`) a custom scheme, as cahokia's iOS app has (`cahokia/mobile/src/auth.rs`), and answer `session.signIn` with it; the new address is a credential change. No Apple account is needed for a simulator. Run it on demand and when a pull request changes the iPad's own files, not on every pull request. No schedule on GitHub: a regular run belongs on our own job runner, as for Android ([native-2-android-weekly](native-2-android-weekly.md)).
