---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

Three records merged but still say Proposed. 0028 (web checks, #988) and 0025 (demo videos) each say "Decided by: Jim (on merging the pull request that adds this record)", and AGENTS.md already treats 0028's WEB rules as binding, so both should read Accepted with the merge date. 0031 (jimhillr.com on a free Cloudflare zone) merged in GitLab MR !11 but says "Proposed (waiting on Jim)", while accepted decision 0029 and AGENTS.md already say every project is served at `<name>.jimhillr.com` (none is today) and five jimhillr-com issue files wait on agent-ignore until 0031 is accepted. Flip 0025 and 0028 to Accepted, and ask Jim with a decision card (cost: $0, Cloudflare Free zone) whether approving !11 accepted 0031; until he answers, reword AGENTS.md's promotion bullet to "will be served". See the [decision drift report](../docs/audits/2026-11-29-decisions-decision-drift.md).
