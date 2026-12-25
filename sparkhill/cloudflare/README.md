# sparkhill/cloudflare

Deploys the sparkhill website (`../website`) to Cloudflare Pages at
<https://sparkhill.jimhillr.com> (Pages project `jimhillr-sparkhill`).
It holds no application code, only the wrangler and mise config. Why the
site is static: [decision 0001](../docs/decisions/0001-static-site-on-cloudflare-pages.md).

Why it's named: like every project's `cloudflare` folder, it is named
after where it deploys to: Cloudflare, for the Spark Hill website.

- `mise run release` runs the website's own `release` task,
  `perseus export --release` and then its 404 page, which writes the static
  site to `../website/dist/exported`.
- `mise run deploy` runs `release`, creates the Pages project within the free
  tier budget (`standards/scripts/free-tiers.sh pages-project`) and uploads
  the site with `wrangler pages deploy`. It needs `CLOUDFLARE_API_TOKEN` and
  `CLOUDFLARE_ACCOUNT_ID`, the repo's existing Cloudflare secrets.
- `mise run ci` checks this config (`tests/config.rs`): the Pages name, the
  output directory, free-plan settings only, and that the website stays
  export-only.

CI deploys on every push to `main` that touches this project or the
website (`# affected-by: ../website` in `mise.toml`), and Weekly CD
rebuilds it every week, like the other `cloudflare` projects. After each
deploy, the website's `@smoke` Playwright tests run against the live site
(`SMOKE_DIR = "../website"`, `SMOKE_PROJECT = "desktop"` in `mise.toml`),
then the `http` evals in `../evals.toml`.

The Blue Eel web app (`../blue_eel`) deploys separately, from
`../blue_eel_manage_worker`, to <https://blue-eel.jimhillr.com>.
