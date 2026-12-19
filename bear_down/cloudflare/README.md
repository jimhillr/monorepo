# bear_down/cloudflare

Deploys the bear_down site to Cloudflare Pages at
<https://bear-down.jimhillr.com>.

- `mise run release` bundles the web app into `../web/dist/public`, then
  runs the season simulation (`bear_down_cli`, which downloads nflverse
  `games.csv`) into the bundle: `rooting.json`, every team's guide, every
  past week and the prerendered `index.html`. With `RELEASE_REUSED=1` it
  starts from a bundle already there and keeps its past weeks
  (`--archive-keep`).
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

On NFL game days,
[bear-down-gameday.yml](../../.github/workflows/bear-down-gameday.yml)
redeploys it once a game the live guide lists has gone final. Each deploy
from `main` that passes its `cd` evals saves `../web/dist` in the Actions
cache (`RELEASE_CACHE` in [mise.toml](mise.toml)); a game-day run restores
the latest one when no commit since it affects bear_down, skips CI and the
app bundle, and simulates only the guides and any past week a final just
completed: about 20 seconds of data on 4 cores, 40 when a week completes,
instead of 6 minutes. It is still a deploy of the same `main` commit.

## Smoke tests after deploy

After CI deploys, it runs the `@smoke` Playwright tests of
[bear_down/web](../web/README.md) (`SMOKE_DIR` in [mise.toml](mise.toml)) in
desktop Chromium against `DEPLOY_URL`, and the `cd` evals in
[evals.toml](../evals.toml) read their results
([After deploy](../../standards/docs/evals.md#after-deploy)). Run them by hand
from this directory with `mise run smoke`, or from `bear_down/web`:

```bash
BASE_URL=https://bear-down.jimhillr.com npx playwright test --grep @smoke --project chromium
```
