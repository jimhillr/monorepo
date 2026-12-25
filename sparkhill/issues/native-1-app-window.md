---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel native apps / Phase 1: the app, on Linux"
order: 10
added: 2026-12-24
---

Make `sparkhill/blue_eel` build as a native app beside the web build ([decision 0009](../docs/decisions/0009-native-apps.md) items 1 and 6). Add a `native` feature (`dioxus/desktop`, later `dioxus/mobile`) that excludes `web`; give `blue_eel/src/device.rs` a native `Document` that hands each call to the web view the way `WebDevice` hands it to the browser (check it is one of our calls, then run it through `run` in `device.js` or `canvas.js`); bundle those files, the styles and the fonts with the app, with the web app's content security policy or the closest a Dioxus web view allows; leave the Bevy choice out. A throwaway build on 2026-12-24 did this in about 30 lines and practiced a letter end to end, so start from that shape, but don't copy its inlined styles. The web build's size and behavior must not change. Done when `mise run ci` builds it on Linux and a test under a virtual display (Xvfb) opens it, traces b and sees "Great job!". It needs `libwebkit2gtk-4.1-dev`, `libgtk-3-dev` and `libxdo-dev`, which cahokia's desktop build already installs in CI. Share the build steps with `av4/issues/desktop-main-window.md` rather than writing them twice.
