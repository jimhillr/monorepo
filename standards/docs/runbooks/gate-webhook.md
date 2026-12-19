# Turn on the merge gate's GitHub webhook

- **Kind:** one-time, then the `rotate-gate-webhook-secret` settings check every 365 days
- **Status:** done 2026-12-08
- **Time:** about 5 minutes, on a desktop browser
- **Cost:** $0. Each webhook is one Workers request (free plan: 100,000 a day; a busy day is a few hundred).

## What it's for

Jim, 2026-12-08: an approved, green pull request should land within 60
seconds. The merge gate (`forge/merger`) reads GitHub only on odd minutes,
so an approval waits up to about 2 minutes before the gate sees it. With
this webhook, GitHub tells the gate the moment a review approves, a
`CI result` check goes green, a draft is marked ready or `merge-next` is
added; the gate reads GitHub right away and lands within seconds. The
minute cron stays as the backstop, so nothing breaks if the webhook is off
("Webhooks" in [forge/merger/README.md](../../../forge/merger/README.md)).

The reviewer bot (`forge/reviewer`) already has its own webhook, but no cron, so a missed delivery left a pull request unreviewed. The merger's cron calls its `sweep` RPC method every 10 minutes over a service binding, which needs no secret and no step here.

## Why a person

The webhook secret is a credential, and only Jim can change the
`jimhillr-gate` App's settings or set a Worker secret. Agents never hold
it (secrets/AGENTS.md: a key lives only in its target secret).

## Before you start

- A desktop browser, signed in to github.com as `jimhillr` and to the
  Cloudflare dashboard.
- PR "page Jim when a ready change waits 30 minutes" with the webhook route
  has landed and deployed (the merger answers 404 "webhooks are off" on
  `POST /v1/webhooks/github` until the secret exists).

## Steps

Make the secret and paste it into both places in one sitting; don't save
it anywhere else.

1. Open the Cloudflare dashboard > Workers & Pages > `jimhillr-forge-merger`
   > Settings > Variables and Secrets > **Add**. Type **Secret**, name
   `GITHUB_WEBHOOK_SECRET`. For the value, use a long random string (for
   example from a password generator, 40 characters or more). Copy it, then
   **Deploy** (Save).
2. Open <https://github.com/settings/apps/jimhillr-gate>. Under **Webhook**:
   tick **Active**; **Webhook URL**
   `https://jimhillr-forge-merger.jim-hill-r.workers.dev/v1/webhooks/github`;
   paste the same value into **Webhook secret**. **Save changes**.
3. Open **Permissions & events** on the same App. Under **Subscribe to
   events**, tick **Pull request**, **Pull request review** and **Check
   run**. **Save changes**. Accept the change on the installation if GitHub
   asks.
4. Clear the clipboard.

## Verify

On the App's **Advanced** tab, **Recent Deliveries** shows the `ping` and
later events answered 202 or 204. Within 10 minutes the merger log says "reviewer sweep: 200" (Cloudflare > `jimhillr-forge-merger` > Logs). Approve any green pull request: it lands
within about a minute, and the merger log says "webhook pull_request_review:
reading github now".

## Undo or rotate

- **Rotate:** repeat steps 1 and 2 with a new value (step 1 replaces the
  secret). Deliveries in between get 401 and the cron still lands everything.
- **Undo:** untick **Active** on the App's webhook, and delete the Worker
  secret. The gate goes back to polling.

## Secrets and permissions

`GITHUB_WEBHOOK_SECRET`, held only by the Worker secret on
`jimhillr-forge-merger` and the App's webhook setting. Admin of the
`jimhillr-gate` App and of the Cloudflare account, both Jim only.

## Remove the old sweep secret (one time, 2026-12-08)

Done by Jim on 2026-12-19 (HUM-33XQ): `SWEEP_SECRET` no longer exists on
either Worker, and no code reads it. Kept here as the record of how it was
removed.

The first version of the reviewer sweep used a shared secret,
`SWEEP_SECRET`. The sweep is now an RPC method over a service binding, so
once that change has deployed, the secret does nothing. Delete it:

1. Cloudflare dashboard > Workers & Pages > `jimhillr-forge-merger` >
   Settings > Variables and Secrets: delete `SWEEP_SECRET`.
2. Do the same on `jimhillr-forge-reviewer`.
3. Verify: within 10 minutes the merger log still says "reviewer sweep:
   200".
