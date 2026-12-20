# forge decision 0015: The agent push relay is a forge Worker, not part of secret management

- Status: Proposed (Jim asked for the move on 2026-12-19; this record says
  how). Accepted when Jim approves the PR that adds it.
- Date: 2026-12-19
- Deciders: Jim
- Asked by: Jim, 2026-12-19 22:20 UTC: "I just realized we put all this
  functionality into the broker. That is definitely not the right project
  for this. Once it is up and running we should refactor this so that it
  is a part of the forge project. This is very much the concern of the
  forge not the broker. The broker should only ever be worried about
  secrets and secret management." And on naming: "Maybe we just call it
  secrets and refer to everything it does as secrets or secret
  management." 22:22 UTC: "Everything you said seems reasonable. Let's do
  that."
- Related: forge [0014](0014-app-only-push-through-broker.md) (the relay
  and its rules, unchanged here), forge
  [0005](0005-machine-identities.md), secrets
  [0001](../../../secrets/docs/decisions/0001-secrets-domain.md) and
  [0002](../../../secrets/docs/decisions/0002-broker-hardening.md),
  standards [0048](../../../standards/docs/decisions/0048-every-name-can-change.md)
  (resource IDs), [secrets/AGENTS.md](../../../secrets/AGENTS.md)
  ("Secret management only issues tokens").

## Context

Forge decision 0014 put the git and `/changes` relay inside the secrets
Worker (`jimhillr-secrets`, now in `secrets/service/`), because that host
was the only one the `jimhillr` Claude cloud environment could reach with
the agent key attached as a network secret. It landed as 7fd8576 and
works: agent pushes and PRs go out as `jimhillr-agt-app[bot]`.

But the relay is forge work: it picks a forge per branch, parses git's
ref commands, allowlists PR calls and keeps per-forge write budgets. None
of that is secret management, and it doubles the code in the one service
that can mint forge tokens (about 1,650 of its 4,800 lines), so every
relay change is reviewed as a minting change.

What the cloud environment allows today (checked 2026-12-19 with
`get_environment`): eight allowed hosts, one of them
`jimhillr-secrets.jim-hill-r.workers.dev`, and one network secret, the
`X-Jimhillr-Agent-Key` header on that host. No other Worker host is
reachable. The environment can be edited through Claude's
`update_environment` tool, and every edit shows Jim an approval card;
nothing changes until he approves.

## Options considered

How sessions reach a forge relay that lives on its own host:

| Option | What Jim does | Long-lived keys | Cost |
| --- | --- | --- | --- |
| A. The relay's host gets its own copy of the agent key as a second network secret | Add the host and a second network secret with the key's value, by hand in the environment settings | The same agent key now also in the forge Worker | $0 |
| **B. Secret management issues callers a short-lived relay token (chosen)** | Approve one card that adds the relay host to the allowed hosts | None new: the relay holds no key at all | $0 |
| C. Secret management keeps forwarding requests to the forge Worker over a service binding | Nothing | None new | $0, but secret management still proxies forge traffic, which is what Jim asked to stop |

Option A copies a root secret into a second service and needs Jim to paste
a key, which the IaC-first rule and secrets decision 0002 both push
against. Option C keeps the relay's traffic flowing through secret
management. Option B leaves secret management doing only what it is for,
issuing and checking credentials, and Jim's only step is one approval.

## Decision

1. **The relay moves to a new forge Worker**, `forge/relay`, deployed as
   `jhr-sv-p1-hkkrj6te` (a resource ID from `chores resource-id new`,
   NAM-202, with its record in `forge/docs/resources/`; the Worker's
   name is also its `workers.dev` host, so it gets an ID rather than a
   name that might change). It takes `git_relay.rs`, `routing.rs`,
   `changes.rs`, `glue_relay.rs` and the per-forge write budgets and
   branch routes from secret management unchanged, with the same routes
   (`/git/monorepo.git`, `/git/push/<branch>.git`, `/changes`). The
   rules in decision 0014 still hold word for word.
2. **Callers get a relay token from secret management.** `chores creds`
   calls `POST /mint {"host":"relay"}` on secret management with the
   agent key (added by the network secret, as today) or a browser-approved
   session. Secret management answers with a token that lasts one hour
   and is good only for the relay, and `chores creds push|pr|change` send
   it to the relay as a bearer token. A leaked relay token can push only
   `claude/*` branches for at most an hour, the same as the agent key can
   today, and can't mint anything.
3. **The relay asks secret management, over a service binding, both to
   check that token and for a forge token.** Two Workers RPC methods on
   secret management, reachable only by a Worker bound to it (the same
   pattern as the merger's `REVIEWER` binding): `verify_relay_token` and
   `forge_token(host)`. The relay holds no secret of its own, the GitHub
   App key and the GitLab token stay only in secret management, and no
   forge token enters a session (decision 0014's main point). If the
   relay is ever compromised it can ask for forge tokens, which it can
   already use today; it can't get the agent key or the App key.
4. **Jim's one step: approve adding the relay host to the environment.**
   Once the Worker is deployed, the build thread calls
   `update_environment` to add `jhr-sv-p1-hkkrj6te.jim-hill-r.workers.dev`
   (or the host after the `workers.dev` subdomain rename) to the
   `jimhillr` environment's allowed hosts, and Jim approves the card. No
   new network secret. The Antigravity environment gets the same host
   through [HUM-Q64Z's runbook](../../../standards/docs/runbooks/secrets-custom-domain-allowlist.md)
   steps, since it has no such tool.
5. **Then secret management drops the relay.** After `chores creds` uses
   the relay host and a live push and PR through it pass, a PR deletes
   the relay routes, modules and the `routes` and per-forge budget state
   from secret management. Its mint budget and stops stay. Until then the
   old routes keep working, so no thread loses its way to push.
6. **Names.** The domain and project are `secrets`; the Worker in
   `secrets/service/` (renamed from `secrets/broker/` in the PR that
   adds this record) is the secret management service; what it does is
   secret management. The word "broker" is dropped from living docs and
   code; decisions, audits and reviews written before the rename keep it,
   since they are records. The Worker keeps its fixed name
   `jimhillr-secrets` (listed in the NAM-207 baseline) until its own
   custom-domain issue moves callers to `secrets.jimhillr.com`.

## Phases

Each is one PR, in this order:

1. This record, plus the `secrets/broker` to `secrets/service` rename and
   the wording change (no behavior change).
2. Build `forge/relay` and its resource record, add the relay token and
   the two RPC methods to secret management, deploy both, and ask Jim to
   approve the allowed host
   ([issue](../issues/relay-worker-phase-2-build.md)). The same phase adds read routes for reviews and
   whether a change landed, so threads can watch their own PRs without
   the claude.ai GitHub connection
   ([issue](../issues/relay-read-pr-status.md)).
3. Point `chores creds` at the relay host, test a live push and PR, then
   delete the relay from secret management and retire nothing else
   ([issue](../issues/relay-worker-phase-3-switch.md)).

## Cost at scale

$0 a month now, at 5x and at 100x. One more Worker on Workers Paid
(already on). Every push or PR call adds two service-binding calls,
which Cloudflare doesn't bill as requests, plus one extra mint call per
hour per session. At 100x agent traffic, a few thousand relay calls a day,
it stays inside the included 10 million requests a month. Tightest limit:
Workers Paid's included requests, far off. Claude effort: phase 1 about
half a thread day, phase 2 about a thread day, phase 3 under half a day.

## Downsides

- One more deployed Worker to keep healthy, with its own `/version.json`,
  status routes and deploy token (iam decision 0002).
- A relay outage and a secret management outage now both stop pushes; the
  relay depends on secret management for every call. Both run on the same
  Cloudflare account, so the failure domain doesn't really grow.
- For a short while (phases 2 and 3) the relay exists in two places. The
  old copy is deleted in phase 3, and no rule changes in between.

## Risk changes

- Better: secret management shrinks back to minting and checking, so a
  relay bug can no longer sit in the same code as the App key, and a
  change to the relay is no longer a minting change.
- Better: the relay host never sees the agent key; it gets one-hour
  tokens only good for the relay.
- Same: what an agent can do through the relay (decision 0014's rules).

## Addendum (Jim, 2026-12-19 22:48 UTC): pick the forge by CI minutes left

Jim: "Now that we have 2 forges and an api in front of them, I think we
can do something smart like use gitlab always if there are ci minutes,
only then use github until it's minutes are up and then use cloudflare
containers after that."

This replaces decision 0014's default ("new PRs go to GitHub") for the
relay's routing rules, once built. On a branch's first push the relay
picks, in order: GitLab while its CI minutes for the month last, then
GitHub while its minutes last, then the forge whose CI runs on the
Cloudflare Containers seat. A stopped forge is still skipped, and a
branch keeps the forge it got (one change, one forge). Minutes come from
the same numbers `chores forge minutes` reads
([ci-budgets.toml](../../ci-budgets.toml)). The Containers seat doesn't
exist yet ([issue](../../issues/private-github-containers-seat.md)), so
until it does the last step falls back to GitHub. Built in the relay
([issue](../../issues/relay-route-by-ci-minutes.md)); today's
`FORGE_DEFAULT` and `GITLAB_MINUTES_LOW` knobs stay until then.
