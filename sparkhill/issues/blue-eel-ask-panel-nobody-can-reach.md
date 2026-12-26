---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-26
---

Decide whether **Ask** in Practice settings stays, and take it out if not. During a learner session, with guardian features back on, [share_panel.rs](../blue_eel/src/components/share_panel.rs) lets a guardian type an expert's email and ask to share, a request they then approve themselves under Sharing. A guardian's left bar has had no Practice settings since decision 0008 ([actor.rs](../blue_eel/src/actor.rs)) and nothing else links to `/settings`, so a guardian with no other role can't get to it, and they can share directly on Sharing in fewer steps. Removing it means the form, `Part::AskToShare`, `share::ask` and the Worker's ask action, with their tests; the panel's words for a guest stay. The guide stopped describing it on 2026-12-26.
