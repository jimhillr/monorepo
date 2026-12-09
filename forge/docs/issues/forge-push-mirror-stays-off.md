---
kind: fix
priority: priority
tags: [agent-generated]
epic: Incident 2026-12-05 auto-merge-bypassed-gate
order: 5
added: 2026-12-05
---

Incident: [2026-12-05 auto-merge bypassed the gate](../../../operate/docs/incidents/2026-12-05-auto-merge-bypassed-gate.md).

Forge decision 0007 says "The GitLab push mirror turns off in the same step that landing turns on." It didn't. The old GitLab-to-GitHub push mirror (the gitlab-mirror deploy key, which GitHub credits to Jim as `jimhillr`) was still on when the gate went live on Dec 1. On 2026-12-05 at 06:26:04 UTC it force-pushed GitHub main from 2cb74530 back to GitLab's 2defd229, then at 06:27:17 pushed 8122da60, racing the gate. It looked like misuse of Jim's account until the recovery thread traced it; Jim's security log showed nothing.

1. Jim deleted the mirror at 06:32 UTC. Confirm it: GitLab's remote mirrors API for the project lists none, and the gitlab-mirror deploy key is gone from GitHub (or has no write access). Jim deleted the deploy key and the Default ruleset's Deploy keys bypass on 2026-12-08; an agent still confirms both through the API.
2. Add a check that keeps it off: the forge conformance suite or a weekly settings check fails if GitLab lists any push mirror or GitHub lists a deploy key with write access, and list both in standards/settings.toml.
3. Walk decision 0007's cutover list and confirm each step was done, recording each check in forge/docs/; anything missed becomes an issue.

Done when both checks pass on a scheduled run and the cutover list is confirmed step by step.
