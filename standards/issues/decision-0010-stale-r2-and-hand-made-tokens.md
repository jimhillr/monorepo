---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Decision 0010 contradicts the decisions around it. Its header and item 3 say state is in R2 ("decision 0009 (state in R2)", "The state store's key (R2, decision 0009)"), but 0009 put state in a Worker with D1 behind read and write passwords, and keeps R2 on Hold. Item 3 says "Jim creates and rotates all of these by hand", and its GitHub row is a fine-grained token on Jim's account, but decision 0011 has Infra Mint make every token from bootstrap credentials, and the GitHub side is the infra GitHub App. Item 7's check that `jimhillr-agt` has Write predates forge decision 0005 (no machine user accounts). Add a dated amendment to 0010 that points item 3 and the state-key paragraph at 0009 and 0011 and item 7 at forge 0005, and mark it "Accepted (amended by 0011)" in the index. See the [decision drift report](../docs/audits/2026-11-29-decisions-decision-drift.md).
