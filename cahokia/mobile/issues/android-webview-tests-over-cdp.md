---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-21
---

Run Cahokia's page checks inside the real Android app ([research](../../../standards/docs/research/2026-12-e2e-ui-testing.md#native-apps-what-builds-what-tests-them-and-the-proposal)). After [android-emulator-smoke](../../../chores/issues/android-emulator-smoke.md) starts the debug APK in the emulator (with WebView debugging on in debug builds), forward the WebView's DevTools socket with `adb forward tcp:9222 localabstract:webview_devtools_remote_<pid>`, attach Skyvern's rustwright with `connect_over_cdp` (telemetry off, E2E-008), and check the home page and the family tree render. Rust only; no Appium or Python.
