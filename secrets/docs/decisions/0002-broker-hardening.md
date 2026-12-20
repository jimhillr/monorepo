# 0002. Harden the broker's front door in layers, with mTLS later

- Status: Accepted (Jim, decision card, 2026-11-29 19:54 UTC: "Accept the layered order")
- Date: 2026-11-29
- Deciders: Jim
- Asked by: Jim, 2026-11-29: "So you asked me to make a 40+ character agent key. That still seems pretty brute force-able for our super important secret broker. Is there a better solution for this such as mTLS?" Then: "It is not a critical need but something we should include in the risk domain's technical roadmap."
- Number: project-local, like [0001](0001-secrets-domain.md).
- Related: secrets [0001](0001-secrets-domain.md) (the broker), repo [0007](../../../standards/docs/decisions/0007-infrastructure-as-code.md) (dashboard settings in `infra`), [0010](../../../standards/docs/decisions/0010-credential-second-approval.md) (credential second approval) and [0011](../../../standards/docs/decisions/0011-mint-secrets-by-workflow.md) (mint by workflow), forge [0005](../../../forge/docs/decisions/0005-machine-identities.md) (machine identities), the risk domain's [technical roadmap](../../../risk/docs/roadmap.md#technical-roadmap).

## Context

The live broker, `jimhillr-secrets` on `workers.dev`, trusts one thing: the
agent key every session sends as a header. A key holder gets a 1-hour
`jimhillr-agt` GitHub App token, at most 30 an hour.

**Guessing the key isn't the weak spot.** 40 random characters from 62
symbols is about 238 bits. At a billion guesses a second, finding it would
take far longer than the age of the universe, and Cloudflare's network
would refuse that traffic long before. The broker compares keys in constant
time (`policy::key_matches`).

**Leaking it is.** On 2026-11-28 a GitLab token leaked into a session log.
The agent key sits in the same kind of place. Whoever holds it can mint
tokens that push branches and open MRs, which could put code in front of a
reviewer that later ships to end users. That is why the risk domain cares,
though the secrets domain owns the broker.

The 2026-11-29 secrets audit found more gaps in the first slice: every
mint is only a log line, no one is alerted, one key is shared by all
sessions, anyone with it can `/stop` minting for an hour, wrong-key
attempts aren't counted, the roots are plain Worker secrets rather than
Secrets Store, and broker changes skip the `minting` second review. Its
issues are `service-audit-log-and-alerts.md`,
`service-roots-not-in-secrets-store.md` and
`service-changes-are-minting-changes.md`, landing in `docs/issues/` with
the daily audit harvest.

## Options considered

| Option | What it stops | Works today? | Money now, 5x, 100x |
| --- | --- | --- | --- |
| A. **mTLS**: sessions present a client certificate | A leaked header alone, since the private key never travels in a header | **No.** Access mTLS isn't on the Zero Trust Free plan (pay-as-you-go is per seat). Zone-level mTLS needs a custom domain such as `secrets.jimhillr.com`, not `workers.dev`. And Claude cloud sessions can only add headers through their proxy, not present a certificate. | Blocked. Zone mTLS's plan limits are to be confirmed when it is unblocked. |
| B. **Cloudflare Access service token** in front of the broker | All traffic without the token, before the Worker runs: scanning, guessing, `/stop` abuse, and a leaked agent key used on its own | Yes. Access protects a Worker's own `workers.dev` URL in one step, and service tokens are on the Free plan. | $0, $0, $0 |
| C. **Short key life**: rotate the agent key every 30 days, with a current and a next key so no session breaks | A key leaked weeks ago | Partly. The broker side is easy. Writing the new key into the Claude environment can't be done by Infra Mint today. | $0 at every scale |
| D. **Audit log and alerts**: every mint and refusal in the broker's Durable Object, an email to Jim on unusual use, wrong-key lockout | Silent misuse | Yes. | $0 at every scale (Durable Objects SQLite and Email Routing, both free) |
| E. **Per-session identity**: a workload identity token from the platform, or a key per thread | Tracing a mint to one session, and revoking only that one | No. The platform has no such token today (plan 4.8 point 5). | $0 when it exists |

Option B and the agent key are both static headers held in the same
environment, so a leak of the whole environment still leaks both. B's
value is that the broker is no longer reachable from the internet at all,
and a key that leaks alone, as yesterday's GitLab token did, opens nothing.

## Decision

Harden in layers, cheapest and most useful first. Each layer is one issue
in `docs/issues/` under the epic `secrets / Broker hardening`:

1. **Now: Access in front of the broker** (option B,
   [service-access-service-token.md](../issues/service-access-service-token.md)).
   The Access application and policy are OpenTofu in `infra` (decision
   0007). The service token's secret is never in state, so it is made by
   API, not by OpenTofu (IAC-002). The broker also checks Access's signed
   JWT, so a route that skips Access still fails closed. `/health` and
   `/version.json` stay behind Access too; evals use the same token.
2. **Now: log, alert and lock out** (option D, the audit's issue), plus
   the audit's Secrets Store and `minting` path issues.
3. **Next: rotate the agent key every 30 days** (option C,
   [service-agent-key-rotation.md](../issues/service-agent-key-rotation.md)).
4. **Later: mTLS or platform identity** (options A and E,
   [service-client-certificates.md](../issues/service-client-certificates.md)),
   when Claude cloud sessions can present a client certificate or a
   workload identity token, and the broker has a custom domain under
   decision 0031.

Every layer changes who can mint, so each is a `credential` change Jim
approves under decision 0010, on top of the MR.

## Cost at scale

$0 a month now, at 5x and at 100x. No Claude Code money beyond build
effort: about one thread each for layers 1, 2 and 3, out of the $25 a
month budget.

| Item | Now (5 threads) | 5x | 100x | Free limit |
| --- | --- | --- | --- | --- |
| Broker requests | about 150 a day | about 750 | about 15,000 | Workers 100,000 a day |
| Mint cap | 30 an hour, shared | 30 an hour, shared, near its limit | Needs a per-session cap (layer 2) | Ours to set |
| Access | 1 application, 1 service token, 0 seats for agents | Same | Same, or one token per runner | Zero Trust Free, 50 seats |
| Audit rows | about 150 a day | 750 | 15,000 | Durable Objects Free |
| Alert emails | 0 to a few a week | Same | Same | Email Routing, free |
| mTLS (layer 4) | Not used | Not used | Custom domain (no new cost under decision 0031); plan limits to confirm | Access mTLS not on Free |

## Downsides

- Access adds a dependency: if Zero Trust is down or misconfigured,
  nothing mints. The broker already fails closed, so the outcome is
  stopped work, not a leak.
- Two static headers are not two independent factors while both live in
  one environment. Real independence waits for layer 4.
- Rotation needs Jim to paste the new key until the environment can be
  written by automation, so 30 days may slip. A settings check reminds
  him.
- Zero Trust's settings and its free seat count become one more thing the
  billing check and the tech radar have to cover.
