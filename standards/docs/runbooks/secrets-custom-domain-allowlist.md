# Allow secrets.jimhillr.com in Claude and Antigravity environments

- **Kind:** one-time
- **Status:** open ([issues/human/secrets-custom-domain-allowlist.md](../../../issues/human/secrets-custom-domain-allowlist.md), `HUM-Q64Z`)
- **Time:** about 3 minutes
- **Cost:** $0 (uses existing Cloudflare custom domain `secrets.jimhillr.com` on Workers Free)

## What it's for

Allows cloud agent sessions (Claude and Antigravity) to reach secret management at `https://secrets.jimhillr.com` instead of `https://jimhillr-secrets.jim-hill-r.workers.dev`. The browser approval URL (`GET /admin/approve`) already uses `secrets.jimhillr.com` to avoid Safe Browsing warnings on `*.workers.dev`; adding `secrets.jimhillr.com` to both environments' network allow-lists (and Claude's `X-Jimhillr-Agent-Key` network secret) unblocks switching `SECRETS` in `chores/src/creds.rs` and setting `workers_dev = false` on `secrets/service` ([workers-dev-off-broker-host](../../../secrets/issues/workers-dev-off-secrets-host.md)).

## Why a person

Cloud environment network allow-lists and network secrets live only in the Claude and Antigravity web settings UIs, and no IaC provider or API lets an agent edit them.

## Before you start

- Signed in to Claude (project settings for `jimhillr`) and Antigravity (network access settings).
- The `secrets.jimhillr.com` custom domain is live (`https://secrets.jimhillr.com/health` returns `200`).
- The agent key ("jimhillr agent key") is in your password manager if Claude's UI requires re-entering the value when adding a network secret host.

## Steps

1. **Claude (`jimhillr` cloud environment):**
   - Open Claude project settings > cloud environment > **jimhillr** (gear icon).
   - Under **Network secrets**, add a network secret for host `secrets.jimhillr.com`, header `X-Jimhillr-Agent-Key`, value the agent key (keep the existing `jimhillr-secrets.jim-hill-r.workers.dev` entry until `chores/src/creds.rs` switches over).
   - Under **Allowed hosts**, add `secrets.jimhillr.com` (keeping `jimhillr-secrets.jim-hill-r.workers.dev` during the transition).
   - Save.
2. **Antigravity (global / project network permissions):**
   - Open Antigravity network access settings and set `secrets.jimhillr.com` to **Allow** (keeping `jimhillr-secrets.jim-hill-r.workers.dev` allowed until `chores/src/creds.rs` switches over).
   - Save.

## Where secrets go

- Claude: `X-Jimhillr-Agent-Key` stays in the `jimhillr` cloud environment's Network secrets (injected by the proxy on outbound requests to `secrets.jimhillr.com`; never readable by shell commands or committed to git).
- Antigravity: none (uses browser-approved device sessions via `chores creds login`).

## Verify

- In a new Antigravity or Claude session, run `curl -fsS https://secrets.jimhillr.com/health` and confirm it returns `200`.
- Reply "done HUM-Q64Z" in any thread so an agent deletes `issues/human/secrets-custom-domain-allowlist.md` and finishes `secrets/issues/workers-dev-off-secrets-host.md`.

## Undo or rotate

Remove `secrets.jimhillr.com` from the allowed hosts and Claude network secrets; `chores creds` continues using `jimhillr-secrets.jim-hill-r.workers.dev` until `SECRETS` in `chores/src/creds.rs` is updated.
