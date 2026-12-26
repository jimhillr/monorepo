---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-21
---

Nothing installs or starts the Android builds we publish; the first launch of Controlled Chaos's APK was Jim's, and it [failed on his Pixel 8](../../controlled_chaos/issues/android-apk-fails-on-pixel-8.md) (E2E-007, [decision 0053](../../standards/docs/decisions/0053-e2e-ui-testing.md)). Add a `chores` command that, given an APK, installs it on a running emulator with `adb`, starts its main activity, waits for the first frame, saves a `screencap`, and fails if `logcat` shows a crash or the process is gone after 30 seconds. Run it in the weekly job of [nightly-downloads.yml](../../.github/workflows/nightly-downloads.yml) after each game's Android build, on a Linux x86_64 runner with KVM turned on (GitHub's standard Linux runners support it), keeping the screenshot as an artifact. No Appium, Node or Python: `adb` and the emulator from the Android SDK the build already installs. This also covers [the nightly cahokia/mobile build](../../cahokia/issues/nightly-job-builds-cahokia-mobile-android.md), which can use the same command once that app builds for Android in CI. iOS is not covered: it needs macOS runners. Controlled Chaos and Cahokia are not priority products, so this is backlog. [Research](../../standards/docs/research/2026-12-e2e-ui-testing.md#mobile-gaps).
