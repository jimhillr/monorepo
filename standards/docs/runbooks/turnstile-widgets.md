# Make a product's Turnstile widget

- **Kind:** on demand (a product's API starts minting site passes)
- **Status:** Bear Down first (`jimhillr-bear-down`), 2026-12
- **Time:** about 2 minutes of Jim's time: one PR approval and one Infra
  Mint approval
- **Cost:** $0 (Turnstile's free plan: 20 widgets, unlimited checks; one
  GitHub secret; Infra Mint runs on free Actions minutes)

## What it's for

A product's API answers its `site-only` endpoints only for a site pass, and
mints a pass only after Cloudflare Turnstile confirms a browser on the
product's own site
([cost decision 0005](../../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md)).
Each product has one invisible widget for its site's hostname. Its
**secret key** lets the API Worker call `siteverify`; its **sitekey** is
public and lives in the page.

## Why a person

Nothing to do by hand: Infra Mint makes the widget. OpenTofu can't,
because the widget's secret would land in its state (secrets rule 1).
Jim approves twice because it is a credential (decision 0010): the PR
that declares it in [infra/docs/secrets.toml](../../../infra/docs/secrets.toml)
(`mint = "turnstile-widget"`), and the Infra Mint run that waits in
`infra-credentials`.

## What the mint does

1. With the bootstrap token, makes a token named `<widget>-mint` holding
   only Account > Turnstile Sites Write, expiring in a day.
2. With it, makes the widget (invisible, the declared `domains`, no
   ephemeral IDs), or updates it and rolls its secret if it exists
   (`rotate_secret`, the old secret valid two more hours).
3. Puts the secret in the `production` secret
   `<PRODUCT>_TURNSTILE_SECRET_KEY`, masked, and prints the sitekey in the
   job summary.
4. Deletes the `<widget>-mint` token, whatever happened.

The next deploy of the product's API Worker puts the secret into its
Worker secret `TURNSTILE_SECRET_KEY` (`standards/tasks/cloudflare-worker.toml`;
the deploy step hands it only to that Worker).

## Steps

1. Approve the PR that declares the widget.
2. When Infra Mint waits in `infra-credentials`, approve it.
3. An agent commits the sitekey from the run's summary into the page by
   PR, and redeploys the API Worker.

## Verify

- The Infra Mint summary lists `<PRODUCT>_TURNSTILE_SECRET_KEY` and the
  sitekey.
- The API's `POST /v1/pass` no longer answers `503 pass_unavailable`.
- dash.cloudflare.com > Turnstile shows the widget, and no `-mint` token
  is left under Account API Tokens.

## Undo or rotate

- Rotate: raise the credential's `generation` in a PR; the next Infra Mint
  rolls the secret and the next deploy installs it. The scheduled
  quarterly run does the same.
- Remove: delete the declaration and the widget's sitekey from the page in
  one PR, then delete the widget in the dashboard (a `needs-human` step).
