# sponsor

The sponsorship portal
([cost decision 0001](../cost/docs/decisions/0001-sponsorship-portal-and-payments.md),
[plan](../cost/docs/plans/2026-12-sponsorship-portal.md)): a Rust
Cloudflare Worker, `jimhillr-sponsor`, at
<https://sponsor.jimhillr.com>. Plane `shared`, kind `service`.

| Path | What it does |
| --- | --- |
| `/` | Every app that takes sponsorship ([apps.toml](apps.toml)). |
| `/<app>?from=<placement>` | The app's page: the promise, the facts and the form, carrying the link's `from` tag. "Opens soon" until a seat is on. |
| `POST /go` | Checks the form ([src/go.rs](src/go.rs)) and redirects to Stripe's hosted checkout with the app and placement written on the payment ([pay](../pay/README.md)). |
| `/<app>/thanks` | After checkout. |
| `/privacy` | What we keep, what Stripe keeps, for how long and how to ask, built from [docs/privacy.toml](docs/privacy.toml). |
| `/llms.txt`, `/sitemap.xml`, `/livez`, `/healthz`, `/startupz`, `/version.json` | For agents and probes. |
| `/readyz` | `200 live`, or `503 degraded` when the Stripe seat is `on` without a usable key. It never says why; the reason is only in the Worker's logs. |

[seats.toml](seats.toml) is the only switch: Stripe takes payments only
when its state is `on` and the Worker has the `STRIPE_PORTAL_KEY` secret.
Both files are compiled in, so a change is a PR and a deploy.

The look is the design system's, the same as the jimhillr site: `/` wears
the `jimhillr` theme and its sunrise, and each app's pages wear that app's
`theme` and icon from [apps.toml](apps.toml), so someone who follows
"Sponsor" out of an app lands on a page that looks like the app.
`release:assets` in [mise.toml](mise.toml) copies the style sheets and
icons into `public/`; [static/style.css](static/style.css) is layout only, and
[static/_headers](static/_headers) gives these files the Worker's security
headers. The browser tab shows the portal's own icon
([docs/favicon.toml](docs/favicon.toml)), or the app's on its pages.

No JavaScript, no cookies, no personal data: the Worker counts views and
checkouts by app, event and placement in Analytics Engine, nothing more.
The money run (phase 2 of the plan) books settled payments from Stripe;
the portal never touches the ledger.

## Develop

```bash
mise run ci        # fmt, clippy (host and wasm32), wasm build, tests
mise run release   # worker-build
cargo kani         # the proofs in src/verification.rs (`chores verify setup` first)
mise run dev       # wrangler dev, with "opens soon" until a test key is set
```
