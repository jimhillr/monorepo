---
kind: todo
priority: backlog
tags: [agent-generated]
epic: secrets / Secret management hardening
order: 30
added: 2026-11-29
replaced_by: [secrets/docs/issues/zero-trust-2d-remove-agent-key.md]
---

Rotate secret management's agent key every 30 days ([decision 0002](../decisions/0002-broker-hardening.md) layer 3, Jim 2026-11-29: short key life). Secret management accepts a current and a next key (`AGENT_KEY` and `AGENT_KEY_NEXT`), logs which one each mint used, and drops the old one once no session has used it for a day. Infra Mint makes each new key and pipes it straight into the Worker secret. Writing it into the Claude cloud environment can't be automated today, so until it can, a settings check asks Jim every 30 days, and the issue's MR adds that check and its runbook. Revoking a key must stay one secrets call (plan 4.8 point 4). Cost $0 at every scale. It is a credential change (decision 0010). Cross-domain: the risk domain's [technical roadmap](../../../risk/docs/roadmap.md#technical-roadmap).

Replaced by [removing the key](zero-trust-2d-remove-agent-key.md) (Jim, 2026-12-20: "Yes let's remove the static key").
