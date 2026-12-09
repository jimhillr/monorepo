---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

The nightly Android APK (the first build with touch controls, [#698](https://github.com/jimhillr/monorepo/pull/698)) failed to install or run on Jim's Pixel 8 when he playtested on 2026-12-08; the macOS app played fine, and the browser build wasn't reported. Jim: "i did read recently that pixel 8 phones have really locked down third party app installs though. So maybe we won't be able to test on phones for now." Phone testing is deferred, and controlled_chaos is deprioritized, so this waits.

When it's picked up: first learn whether the install was blocked (a Play Protect or "unknown apps" message), failed ("App not installed", often a signing clash with an older build, see [android-release-key.md](../../standards/docs/runbooks/android-release-key.md)), or the game crashed on start (read `adb logcat` from a debug run). Check the APK's `targetSdkVersion` against what Android 14 and later require, since Android 14 refuses to install apps that target an API level below 23. Google's developer verification for sideloaded apps starts on certified devices (Pixels included) in some countries from September 2026 and elsewhere from 2027, with a free tier for hobbyists who share an app with a small group and an advanced flow for installing unverified apps ([notebookcheck](https://www.notebookcheck.net/Android-will-block-sideloading-of-unverified-apps-starting-next-year.1097806.0.html), [cnx-software](https://www.cnx-software.com/2026/03/20/certified-android-devices-wont-let-user-sideload-apk-app-files-anymore-or-at-least-it-wont-be-straightforward/)). Registering would be a new account and needs Jim's sign-off (cost/AGENTS.md). Then add a step for it to [the playtest runbook](../../standards/docs/runbooks/playtest-controlled-chaos.md).
