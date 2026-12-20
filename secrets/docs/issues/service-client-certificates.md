---
kind: todo
priority: backlog
tags: [agent-generated]
epic: secrets / Secret management hardening
order: 40
added: 2026-11-29
---

Replace the static agent key with a credential that never travels as a header: mTLS client certificates or a platform workload identity token ([decision 0002](../decisions/0002-broker-hardening.md) layer 4, Jim 2026-11-29: "Is there a better solution for this such as mTLS?"). Blocked today: Claude cloud sessions can only add headers through their proxy, not present a certificate or an identity token; Access mTLS isn't on the Zero Trust Free plan; and zone-level mTLS needs secret management on a custom domain under decision 0031, not `workers.dev`. Start when the platform supports either. First confirm zone-level mTLS's plan limits and cost, then write a decision with cost now, at 5x and at 100x. Cross-domain: the risk domain's [technical roadmap](../../../risk/docs/roadmap.md#technical-roadmap).
