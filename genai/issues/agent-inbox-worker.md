---
kind: todo
priority: priority
tags: [agent-generated]
epic: Event hub
order: 40
added: 2026-12-23
---

Phase 4 of [operate decision 0004](../../operate/docs/decisions/0004-event-hub.md), after [the hub exists](../../operate/issues/event-hub-worker.md): build the agent inbox as `genai/inbox`, the only place that knows how to wake an agent vendor. A Worker with a resource ID that subscribes (a `genai/subscriptions/` file) to approved, changes requested, landed and closed; checks the Standard Webhooks signature and drops repeats; and has one module for each vendor in [`genai/agents/`](../agents/README.md), with a new `wake` field in the profile (`fire_api` for Claude, `pull` for Antigravity). The Claude module gathers events for up to two minutes and sends one call of plain lines to the scheduled task's fire API ([docs](https://code.claude.com/docs/en/routines)), under 20 calls an hour, leaving the rest for the next call. Add the scheduled task's doc and prompt to `standards/docs/scheduled-tasks/` (for each line, withdraw any ask to Jim about that change and tell the owning thread), declare its token as the inbox's own secret, and add the human task for Jim to create the token, the one step code can't do. Try a task that wakes the coordinating agent's own session first; fall back to a short new session. $0.
