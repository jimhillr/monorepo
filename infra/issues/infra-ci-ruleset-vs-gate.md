---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-09
---

The GitHub stack ([src/stacks/github.rs](../src/stacks/github.rs)) declares a `CI` ruleset that requires the "CI result" check on main with no bypass. The merge gate pushes each landing as a new commit with no checks yet, so when an apply recreated the ruleset on 2026-12-08 GitHub refused every landing ([incident](../../operate/docs/incidents/2026-12-08-gate-ci-ruleset.md)). The gate already requires green checks on the pull request's head. Either drop the `CI` ruleset from the stack (with `removed` so tofu forgets it rather than deleting it) or document that the gate App must be on its bypass list and check that in a test, then record the choice in the stack's comments.
