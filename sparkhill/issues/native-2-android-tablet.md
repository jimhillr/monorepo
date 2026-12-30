---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel native apps / Phase 2: tablets"
order: 40
added: 2026-12-24
---

Build Blue Eel for Android tablets and run it in an emulator ([decision 0009](../docs/decisions/0009-native-apps.md) items 2 and 7). `dx` 0.7.10 can make an `.aab`, but defaults to target level 34 where Google Play needs 36, so set it. Offer it on large screens only at release (the closed test also takes phones, so 12 testers can be found), handle the Back button, rotation and split screen, and ask for no permission the app doesn't use. Leave the app's file out of Google's backups with `allowBackup="false"` and data extraction rules, checked in the built app's manifest (SPRK-006). `dirs` doesn't know Android's app folder, so give `Kept::on_this_device` (`../blue_eel/src/native/kept_file.rs`) its files folder. Run the launch test of `../../issues/android-emulator-smoke.md` (E2E-007) on a tablet-sized emulator. This is half of the exit test: it opens, traces a letter by touch and keeps progress after a restart. If it can't, say why and compare Tauri (option C) before going on. No store account is needed. Signing in on Android also needs [its callback](../../cahokia/mobile/issues/native-sign-in-phase-5b-android-callback.md) before release. Sign-in needs a custom scheme here too, as on the iPad, and Android doesn't hand the address to the app yet ([phase 5b](../../cahokia/mobile/issues/native-sign-in-phase-5b-android-callback.md)).
