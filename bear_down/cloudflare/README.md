# bear_down/cloudflare

Deploys the bear_down site to Cloudflare Pages at
<https://jimhillr-bear-down.pages.dev>.

- `mise run release` runs the season simulation (`bear_down_cli`, which
  downloads nflverse `games.csv`) into `../web/public/rooting.json`, then
  bundles the web app into `../web/dist/public`.
- `mise run deploy` runs `release`, creates the Pages project within the free
  tier budget (`standards/scripts/free-tiers.sh pages-project`) and uploads
  the site with `wrangler pages deploy`. It needs `CLOUDFLARE_API_TOKEN` and
  `CLOUDFLARE_ACCOUNT_ID`.

CI deploys on every push to `main` that touches bear_down, and Nightly CD
rebuilds it every night so the odds stay fresh: each deploy runs `release`,
so it downloads the latest results, reruns the simulation (a second, same
sized one gives the banner's "odds up from" line) and recomputes the
banner. See
[decision 0009](../docs/decisions/0009-cloudflare-pages-nightly-cd.md).

## Smoke tests after deploy

After CI deploys, it runs the `@smoke` Playwright tests of
[bear_down/web](../web/README.md) (`SMOKE_DIR` in [mise.toml](mise.toml)) in
desktop Chromium against `DEPLOY_URL`, and the `cd` evals in
[evals.toml](../evals.toml) read their results
([After deploy](../../standards/docs/evals.md#after-deploy)). Run them by hand
from this directory with `mise run smoke`, or from `bear_down/web`:

```bash
BASE_URL=https://jimhillr-bear-down.pages.dev npx playwright test --grep @smoke --project chromium
```
