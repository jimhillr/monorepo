---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-23
---

`WebAuthProvider::logout` (`auth_sdk/src/web.rs`) sends the browser to Auth0 without clearing what the page holds in memory. A browser may keep that page in its back/forward cache, so on a shared device the Back button could show the last person signed in again, with their access token. Blue Eel's own sign-out did this in Chromium and was fixed on 2026-12-23 (`session.signOut` in `sparkhill/blue_eel/src/device.js`): the page is hidden on `pagehide` and reloads on a `pageshow` that says `persisted`. Not yet confirmed for the apps that use this library (Cookbook, its management app and cahokia). Check one with Playwright started without `--disable-back-forward-cache`, then do the same in `logout` with a test.
