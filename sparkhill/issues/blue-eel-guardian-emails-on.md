---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-30
---

Turn on Blue Eel's guardian emails: set `GUARDIAN_MAIL = "on"` in the API Worker's [wrangler.toml](../blue_eel_manage_worker/wrangler.toml), in a PR Jim approves. They are off since 2026-12-22 (Jim: "Land with emails off"). Do it by 1 January 2029. The first email about an unopened account is due at the end of September 2029: an account nobody opens for three years is deleted only after its email went out ([decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 8), so while they are off none is, and children's data stays longer than the learner notice says. Before turning them on, send one of each kind to a test account and read it on a phone, and see that a send that is refused shows in the Worker's log. Done when: they are on, and one email about a real share arrived.
