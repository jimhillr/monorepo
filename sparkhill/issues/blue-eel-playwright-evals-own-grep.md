---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Every `playwright` eval in `sparkhill/evals.toml` uses the default grep `@req:<ID>`, so evals of one requirement match the same tests: `go-through-every-level` and `go-through-every-technique` both reported "4 tests passed" in cd run 46271289181, and `no-request-leaves-the-site` also counts the settings panel's no-upload test. Several descriptions also claim checks that aren't `@smoke`, so cd never runs them: `reload-carries-on` ("a sequence keeps its own progress"), `menu-and-settings-in-the-browser` ("Save starts the level again"), `techniques-in-the-browser` (Freeform passes, Tracing is the default and remembered). Give each eval its own `grep` (a tag such as `@eval:go-through-every-technique` on its tests), and either tag the tests its description names `@smoke` or narrow the description to what cd checks. Found by the requirements actor ([report](../docs/audits/2026-11-29-requirements-requirements-reality.md)).
