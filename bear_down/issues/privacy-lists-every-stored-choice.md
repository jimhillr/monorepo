---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

The guide's Privacy section and the in-app privacy note (`web/src/main.rs`) list what the browser keeps as "a team you starred, Dark or Light if you picked one, a random id", but the page also stores the **In market / Out of market** choice (`localStorage` key `bear_down.watch_market`, `web/src/watch.rs`) and a once-per-visit mark in `sessionStorage` for the ranking-view event. Nothing leaves the device, but a privacy list that misses items costs trust ([user trust](../../standards/docs/user-trust.md)). List every key in both places, and add a test that compares the keys the app writes with the ones the guide names. Coordinate with [privacy-note-becomes-link](privacy-note-becomes-link.md), which moves these facts into `docs/privacy.toml`. Found by [the user-docs audit](../docs/audits/2026-12-19-bear_down-user-docs.md).
