---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-21
---

Nothing builds or launches Cahokia's iOS app ([research](../../../standards/docs/research/2026-12-e2e-ui-testing.md#native-apps-what-builds-what-tests-them-and-the-proposal)). Add a weekly job on a macOS runner that builds the app for the iOS Simulator and a `chores` command that drives `xcrun simctl`: boot a current iPhone, install, launch, wait, save a screenshot, and fail when the app's process is gone or the log shows a crash. No Appium, Node or Python. Weekly only: macOS minutes bill at ten times Linux when the repo is private (about $4 a month at one 15-minute run a week). The web view can't be driven (WKWebView needs Safari's inspector protocol), so this is a launch test only.
