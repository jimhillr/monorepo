# secrets roadmap

Dates are targets. Each phase has a checkable gate. The plan is [2026-11-secrets-vision.md](plans/2026-11-secrets-vision.md).

| Phase | Target | Outcome | Gate to leave it |
| --- | --- | --- | --- |
| 0. Write it down | Dec 2026 | [stance.md](stance.md) accepted. Each owning domain's `secrets.toml` lists its names from the forge inventory with plane, credential level, callers and rotation, and each `project.toml` gains `plane` and `kind`. A `chores secrets check` lint matches it against workflows and the rotation table. | Lint green on main. (Jim accepted decision 0001 on 2026-11-28.) |
| 1. Broker, local | Dec 2026 to Jan 2027 | `jimhillr-secrets` Worker under `wrangler dev`: verifies GitHub and GitLab OIDC tokens, mints a 15-minute Cloudflare token and a 1-hour GitHub App token, logs every mint. Conformance cases for wrong ref, wrong project, expired token, replay. | Cases green locally, no real secrets used |
| 2. Broker live for read jobs | Jan to Feb 2027 | Broker on Workers Free with roots in Secrets Store. Infra plan and drift jobs get read tokens from it. The repository-level read secrets are deleted from every forge. Agent sessions use `JIMHILLR_AGENT_KEY` and `chores creds` instead of long-lived GitLab tokens (plan 4.8). | Jim approves the deploy and the move (decision 0010) |
| 3. `write` and `credential` levels | Spring 2027 | Apply and deploy tokens come from the broker, for deploy's compute only. Infra Mint writes roots into Secrets Store, not GitHub. Jim approves credential runs with a passkey on pane. GitHub environments retire. This is forge phase 4's broker. | Jim approves each move as a credential change |
| 4. Shared compute | 2027 | Flux runs jobs whose broker policy says `shared-compute = true`: `none` and 15-minute `read` level only (Jim, 2026-11-28). | Broker phase 2 live, and `read` jobs pass conformance on Flux ([plan section 5](plans/2026-11-secrets-vision.md#5-running-jobs-that-need-secrets-on-flux)) |
| 5. Own hardware | 2030s | Broker replica and root store on our own Oxide nodes through Flux, so roots no longer depend on one vendor. | Our own nodes pass the same conformance cases |

## Broker hardening

Alongside the phases, the live broker's front door gets stronger in layers
([decision 0002](decisions/0002-broker-hardening.md), accepted; Jim,
2026-11-29). Guessing the agent key isn't the weak spot; a leaked key is.
The risk domain tracks the same work on its
[technical roadmap](../../risk/docs/roadmap.md#technical-roadmap), because a
misused broker token could put code in front of end users.

| When | Layer | Issue | Money now, 5x, 100x |
| --- | --- | --- | --- |
| Now | Cloudflare Access service token in front of the Worker, and the broker checks Access's JWT | [broker-access-service-token.md](issues/broker-access-service-token.md) | $0 |
| Now | Audit log, alerts to Jim and wrong-key lockout; roots in Secrets Store; broker paths need the `minting` review | The 2026-11-29 secrets audit's three broker issues | $0 |
| Next | Agent key rotated every 30 days, with a current and a next key | [broker-agent-key-rotation.md](issues/broker-agent-key-rotation.md) | $0 |
| Later | mTLS or a platform workload identity, once sessions can present one | [broker-client-certificates.md](issues/broker-client-certificates.md) | Blocked; to price when unblocked |
