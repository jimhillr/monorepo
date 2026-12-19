---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

Apply the [session clone runbook](../runbooks/session-clone.md) setup script to the `jimhillr` cloud environment once the broker relay is deployed and `git clone https://jimhillr-secrets.jim-hill-r.workers.dev/git/monorepo.git` works from a thread ([forge decision 0014](../decisions/0014-app-only-push-through-broker.md), addendum 2). A thread can set it with the environment tools; check with Jim first, since it changes every new thread. Then retire attaching the GitHub repository to the project.
