# Make the pane GitHub App

- **Kind:** one-time, then a key rotation every 365 days
- **Status:** done 2026-12-19 (HUM-058Y): App ID **6303902**, set as `PANE_APP_ID` in [`pane/cloudflare/wrangler.toml`](../../../pane/cloudflare/wrangler.toml). Rotate the key every 365 days (the `pane-github-app` check in `standards/settings.toml`)
- **Time:** about 5 minutes, desktop browser
- **Cost:** $0 (GitHub Apps are free; the key is a Worker secret on Workers Free)

## What it's for

Pane's Priorities page edits `genai/priorities.toml`. With this App, its
Save button opens the pull request itself as `jimhillr-pane-app[bot]`
(Jim chose this on 2026-12-12), and Jim approves it as usual: the file is
a protected path, so the App can propose a change but never land one.
Without it, Save only copies a request for the chat and an agent opens the
PR. The same App later opens pane's other repo writes
([forge decision 0010](../../../forge/docs/decisions/0010-generated-changes.md)).

## Why a person

Only the owner of a GitHub account can create a GitHub App and its private
key; GitHub has no API for it. The key is a new credential, so it is Jim's
alone under [secrets/AGENTS.md](../../../secrets/AGENTS.md).

## Before you start

- Signed in to GitHub as `jimhillr`, and to the Cloudflare dashboard, on a
  desktop browser.
- A thread has said pane's `/api/priorities` route is deployed (it answers
  "not set up yet" until the key is there).

## Steps

1. Open [this link](https://github.com/settings/apps/new?name=jimhillr-pane-app&description=jimhillr+pane%3A+opens+PRs+for+changes+made+in+pane+%28Priorities+page%29&url=https%3A%2F%2Fgithub.com%2Fjimhillr%2Fmonorepo&public=false&webhook_active=false&contents=write&pull_requests=write). It fills in the name, the description, "no webhook" and the permissions (Contents and Pull requests write; Metadata read comes with them). Check that "Only on this account" is selected, then tap **Create GitHub App**.
2. On the App's page, note the **App ID** near the top. Under **Private keys**, tap **Generate a private key**. Your browser downloads a `.pem` file.
3. Tap **Install App > jimhillr > Only select repositories > jimhillr/monorepo > Install**.
4. Cloudflare dashboard > **Workers & Pages > jimhillr-pane > Settings > Variables and Secrets**: add `PANE_APP_KEY`, type **Secret**, with all of the `.pem` file's text, then **Deploy**.
5. Delete the `.pem` file from your downloads and empty the trash.
6. Tell the thread "pane App made" and the App ID. The ID isn't secret, so a one-line PR sets it as `PANE_APP_ID` in `pane/cloudflare/wrangler.toml`.

## Where secrets go

| What | Where | Kind |
| --- | --- | --- |
| The `.pem` private key | Cloudflare > Workers & Pages > `jimhillr-pane` > Settings > Variables and Secrets | secret `PANE_APP_KEY` |
| The App ID | `pane/cloudflare/wrangler.toml`, by PR | var `PANE_APP_ID` (not secret) |

Never in git, OpenTofu state, a chat or a note, and no copy of the `.pem`
anywhere else.

## Verify

- github.com/settings/installations lists `jimhillr-pane-app` with access to
  `jimhillr/monorepo` only, and its permissions page shows only Contents and
  Pull requests (write) and Metadata (read).
- On pane's Priorities page, change one project and tap Save: a pull request
  by `jimhillr-pane-app[bot]` opens with the new `genai/priorities.toml`.
  Close it if you didn't mean it.

## Undo or rotate

- Rotate: on the App's General page, generate a new private key, replace
  `PANE_APP_KEY`, deploy, then delete the old key there.
- Revoke after a leak: delete the key on the App page first, so the App
  can't act until a new key is stored.
- Undo: uninstall and delete the App (Settings > Developer settings >
  GitHub Apps > the App > Advanced), then delete `PANE_APP_KEY`. Save goes
  back to copying the request.
