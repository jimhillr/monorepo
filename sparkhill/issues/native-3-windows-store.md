---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel native apps / Phase 3: computers"
order: 100
added: 2026-12-24
---

Release Blue Eel in the Microsoft Store ([decision 0009](../docs/decisions/0009-native-apps.md) item 7). `dx` makes `.msi` and `.exe` but not MSIX, and only MSIX is signed free by Microsoft, so add a `chores` step that packs one on a Windows runner. Check touch, pen and mouse, high-DPI screens, and a computer without the WebView2 runtime. Launch it on the runner as a test. Waits on the human task HUM-45VT.
