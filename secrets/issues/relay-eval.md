---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

Add an eval for the broker relay ([forge decision 0014](../../forge/docs/decisions/0014-app-only-push-through-broker.md), Risk changes): from a cloud thread, push `main`, a tag, and a second branch through `/git/push/claude/eval-relay.git` and expect 403 each time with nothing on either forge; push `claude/eval-relay` and expect it on the recorded forge only; call `/changes` for a review or merge path and expect 400; then delete the branch through the relay. Record the forge the branch went to.
