---
kind: todo
priority: priority
tags: [agent-generated]
epic: Tracing accuracy
order: 96
added: 2026-12-06
---

Jim, 2026-12-06: "Every change to curves or lettering should have a lettering version on it so we can use that version to provide feedback." Give each letter set a lettering version (for example `traced 1.0`, `ideal 1.0`) recorded in its folder with a short change log, and bump it on any change to a letter file. A test fails when the letter files change without a bump (hash of the files beside the version). Show the version wherever an expert gives feedback: the settings panel's "For domain experts" group, the compare strip, each saved labelled tracing, the contact sheets and the font's version string, so feedback names the exact shapes it is about. Do this before or with [blue-eel-ideal-letter-set](blue-eel-ideal-letter-set.md).
