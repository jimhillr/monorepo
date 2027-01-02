# sparkhill/blue_eel_cloudflare

Builds the release of the Blue Eel web app (`../blue_eel`): its bundle with
the security headers, route pages and search files it is served with. Blue
Eel's Worker, [`../blue_eel_manage_worker`](../blue_eel_manage_worker/README.md),
serves that bundle as static assets at <https://blue-eel.jimhillr.com>, and
its `release:assets` task runs `release` here. This project deploys nothing
and holds no application code. It used to deploy the bundle to a Cloudflare
Pages project of its own, retired on 2026-12-24
([resources](../../standards/resources.toml)).

- `mise run release` runs the web app's own `release` task, `dx bundle`,
  which writes the site to `../blue_eel/dist/public`, then `split_check`
  (`src/split.rs`), which fails if splitting the wasm could have lost text
  the app uses, then `site_files`
  (`src/site.rs`) adds `robots.txt`, `sitemap.xml` and `llms.txt` (web
  standard WEB-105, WEB-202, WEB-206) and the route pages below, each with
  its own canonical link and `og:url` (WEB-103, WEB-108).
- After each of the Worker's deploys, the deploy job runs the web app's
  `@smoke` Playwright tests against the live site (`SMOKE_DIR` in the
  Worker's `mise.toml`), and the `cd` evals in `../evals.toml` read their
  report.
- `mise run ci` checks this config (`tests/config.rs`): the bundle the
  Worker serves, the headers and a page copy for every route.

Why it's named: it is `blue_eel` plus `_cloudflare`, what Blue Eel needs to
be served from Cloudflare, so it isn't confused with `../cloudflare`, which
deploys the Spark Hill website.

`release` also writes the page to one file per route, such as
`letter.html`, so each of the app's routes loads directly with 200, and to `404.html`, so
any other address answers a real 404 (web standard WEB-106) and the app
shows its wrong-page screen. The pages come
from their entries in `../blue_eel/src/site_pages.rs`, which
`tests/config.rs` checks against the routes in `../blue_eel/src/main.rs`.

Caching follows WEB-305: `_headers` makes every page, `version.json` and
the manifest revalidate, and gives the fonts and icons, whose names stay
the same across builds, a day. `release` then adds a year-long,
`immutable` rule for each wasm and JavaScript file dx named with its
content hash, one rule per file, because Cloudflare joins the values of every
rule that matches a path, so a `/assets/*` rule would also catch the fonts.
`site_files` adds each page's own revalidate rule from its entry too.

Around a deploy, some of Cloudflare's servers have the new version and some
the old ([deploy decision 0005](../../deploy/docs/decisions/0005-safe-to-deliver.md),
items 1 and 2). Two things keep Blue Eel loading:

- The Worker's `release:assets` runs `chores carry-files` after this
  release. It downloads the live build's hashed files into the bundle, so a
  tab opened before the deploy still finds its parts, and writes
  `/build-files.txt`, which lists this build's files and the carried ones.
  Only the build just before is carried. If the live site can't be read, the
  deploy goes out without them and says so. A carried file has no caching
  rule of its own, so a browser checks it on each use.
- [`../blue_eel/public/load-again.js`](../blue_eel/public/load-again.js),
  which runs before the app, asks again for a part that doesn't come, up to
  four times over 15 seconds. When the live site no longer lists the part,
  the page is older than the build before, so it reloads, once for each
  part. `e2e/load-again.spec.ts` in `../blue_eel` tests it.

The practice-screen mode's `/bevy/` files keep their names across builds, so
neither covers them.

CI checks this project when it or the web app changes
(`# affected-by: ../blue_eel` in `mise.toml`), and the Worker, which names
both on its own `affected-by` lines, deploys on the same pushes to `main`.
