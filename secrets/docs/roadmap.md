# secrets roadmap

Dates are targets. Each phase has a checkable gate. The plan is [2026-11-secrets-vision.md](plans/2026-11-secrets-vision.md).

| Phase | Target | Outcome | Gate to leave it |
| --- | --- | --- | --- |
| 0. Write it down | Dec 2026 | [stance.md](stance.md) accepted. Each owning domain's `secrets.toml` lists its names from the forge inventory with plane, credential level, callers and rotation, and each `project.toml` gains `plane` and `kind`. A `chores secrets check` lint matches it against workflows and the rotation table. | Lint green on main. (Jim accepted decision 0001 on 2026-11-28.) |
| 1. Secret management, local | Dec 2026 to Jan 2027 | `jimhillr-secrets` Worker under `wrangler dev`: verifies GitHub and GitLab OIDC tokens, mints a 15-minute Cloudflare token and a 1-hour GitHub App token, logs every mint. Conformance cases for wrong ref, wrong project, expired token, replay. | Cases green locally, no real secrets used |
| 2. Secret management live for read jobs | Jan to Feb 2027 | Secret management on Workers Free with roots in Secrets Store. Infra plan and drift jobs get read tokens from it. The repository-level read secrets are deleted from every forge. Agent sessions use `JIMHILLR_AGENT_KEY` and `chores creds` instead of long-lived GitLab tokens (plan 4.8). | Jim approves the deploy and the move (decision 0010) |
| 3. `write` and `credential` levels | Spring 2027 | Apply and deploy tokens come from secret management, for deploy's compute only. Infra Mint writes roots into Secrets Store, not GitHub. Jim approves credential runs with a passkey on pane. GitHub environments retire. This is forge phase 4's OIDC token exchange. | Jim approves each move as a credential change |
| 4. Shared compute | 2027 | Flux runs jobs whose secrets policy says `shared-compute = true`: `none` and 15-minute `read` level only (Jim, 2026-11-28). | Secret management phase 2 live, and `read` jobs pass conformance on Flux ([plan section 5](plans/2026-11-secrets-vision.md#5-running-jobs-that-need-secrets-on-flux)) |
| 5. Own hardware | 2030s | Secret management replica and root store on our own Oxide nodes through Flux, so roots no longer depend on one vendor. | Our own nodes pass the same conformance cases |

## Secret management hardening

Alongside the phases, the live secret management service's front door gets stronger in layers
([decision 0002](decisions/0002-broker-hardening.md), accepted; Jim,
2026-11-29). Guessing the agent key isn't the weak spot; a leaked key is.
The risk domain tracks the same work on its
[technical roadmap](../../risk/docs/roadmap.md#technical-roadmap), because a
misused secret management token could put code in front of end users.

| When | Layer | Issue | Money now, 5x, 100x |
| --- | --- | --- | --- |
| Now | Cloudflare Access service token in front of the Worker, and secret management checks Access's JWT | [service-access-service-token.md](issues/service-access-service-token.md) | $0 |
| Now | Audit log, alerts to Jim and wrong-key lockout; roots in Secrets Store; secrets paths need the `minting` review | The 2026-11-29 secrets audit's three secret management issues | $0 |
| Next | Agent key rotated every 30 days, with a current and a next key (superseded by Zero-Trust Phase 3 once `AGENT_KEY` retires) | [service-agent-key-rotation.md](issues/service-agent-key-rotation.md) | $0 |
| Later | mTLS or a platform workload identity, once sessions can present one | [service-client-certificates.md](issues/service-client-certificates.md) | Blocked; to price when unblocked |

## Zero-trust dev plane and Claude migration

Every dev-plane endpoint sits behind Cloudflare Access by default with Worker-side JWT verification, Claude migrates onto the same Zero-Trust authentication model as Gemini/Antigravity, and static auth secrets retire ([plan](plans/2026-12-zero-trust-dev-plane.md), Jim, 2026-12-02).

| Phase | Target | Outcome | Gate to leave it | Issue |
| --- | --- | --- | --- | --- |
| 0. Shared verifier & Access IaC | Dec 2026 | Extract `secrets/access` (`secrets_access`) crate from `secrets/service` and `pane/cloudflare` (which already landed fail-closed JWT checks in [#1125](https://github.com/jimhillr/monorepo/pull/1125)); add Cloudflare Access `terrars` bindings + `guard.rs` allowlist in `infra`; register Cloudflare Zero Trust Free (50 seats) on the tech radar and `limits.toml`. | `secrets_access` tests green, `secrets/service` and `pane/cloudflare` use it, `infra` CI + billing check green. | [zero-trust-phase-0-shared-verifier-and-iac.md](issues/zero-trust-phase-0-shared-verifier-and-iac.md) |
| 1. Protect dev-plane endpoints | Dec 2026 to Jan 2027 | Put `pane`, `secrets/service`, `forge/merger`, `forge/reviewer` ([reviewer-zero-trust-sweep.md](../../forge/docs/issues/reviewer-zero-trust-sweep.md)), and `tofu_state` behind IaC-managed Cloudflare Access with minimal status/OIDC/webhook/device bypasses; wire `secrets_access` JWT checks (fail-closed `503`) into those Workers and `forge/gate` (and planned `operate/obs` per [2026-12-agent-observability-zero-trust.md](../../operate/docs/plans/2026-12-agent-observability-zero-trust.md)). | All live dev-plane origins behind Access, status `/version.json` bypasses `200`, `threat live` green, Jim approves `infra-credentials` apply. | [zero-trust-phase-1-protect-dev-plane-endpoints.md](issues/zero-trust-phase-1-protect-dev-plane-endpoints.md) |
| 2. Migrate Claude to Zero Trust | Jan 2027 | Interactive Claude threads use `chores creds login` (0 static keys); deterministic triage moves to GitHub Actions OIDC; unattended Claude tasks switch to Jim's chosen option (Access Service Token JWT or connector-only). | Interactive Claude and Antigravity share `chores creds login`; scheduled tasks run green without `AGENT_KEY`. | [zero-trust-phase-2-migrate-claude-to-zero-trust.md](issues/zero-trust-phase-2-migrate-claude-to-zero-trust.md) |
| 3. Retire static keys & audit gate | Feb 2027 | Delete `AGENT_KEY`/`JIMHILLR_AGENT_KEY` and `TOFU_STATE_*_PASSWORD` (replaced by Access + CI OIDC); add audit gate failing any deployed dev-plane endpoint without Zero Trust. | Static keys removed from code, secrets, and rotation table; `mise run //:audit` enforces dev-plane Zero Trust. | [zero-trust-phase-3-retire-static-keys-and-audit-gate.md](issues/zero-trust-phase-3-retire-static-keys-and-audit-gate.md) |

## Mint and approve in pane

Minting, every secret write (roots included) and their approvals move off
GitHub into secret management and pane, with a change log and a full inventory of
every secret, when it was rotated and who approved it
([plan](plans/2026-12-mint-and-approvals-in-pane.md),
[decision 0004](decisions/0004-mint-and-approve-in-pane.md), proposed;
Jim, 2026-12-12). Issues are the `mint-in-pane-*` files in
[issues/](../issues/).

| Phase | Outcome | Money now, 5x, 100x |
| --- | --- | --- |
| 0. Declare and check | Declarations drive Infra Mint with no typed inputs; PR CI catches read-scope gaps | $0 |
| 1. Change log and inventory | Signed, hash-chained log in secret management; inventory on pane and the `secrets-log` branch | $0 |
| 2. Approve in pane | Passkey approvals on cards secret management computes; GitHub environment reviews dropped | $0 |
| 3. Every write through pane | Hand-written values go through pane, encrypted in the browser; unapproved writes flagged | $0 |
| 4. Secret management mints, roots in Secrets Store | Infra Mint and `infra-credentials` retire | $0 (Secrets Store beta) |
| 5. Other seats | Root store seats 2 and 3 named and priced | $0 while off |
