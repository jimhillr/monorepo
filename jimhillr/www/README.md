# www

The public jimhillr site: one page that sells every product we make, with
its icon, its stage and what's next, and asks people to sponsor them all
over. Jim, 2026-12-08: "a marketing website for all of our jimhillr work
... It needs to look good and sell our projects", and "should only surface
our product pane" (plane), and only the apps in Jim's free app suite:
"We should include metadata in project.toml if a project should show up
there."

- Live: <https://www.jimhillr.com>, served by the edge Worker
  [`../www_worker`](../www_worker/README.md)
- User guide: [../docs/user/README.md](../docs/user/README.md)

## How it works

A Rust binary prerenders the page with Dioxus at build time into `dist/`:
no JavaScript, no cookies, no third-party requests. The edge Worker
[`../www_worker`](../www_worker/README.md) serves `dist/` and removes the
home page's unreleased parts, each marked `data-flag="<key>"`, for
visitors who may not see them (edge flags, standards decision 0018). It reads, from the
repository root:

| What | From |
| --- | --- |
| Which projects to show | Every top-level folder whose `docs/project.toml` says `showcase = true` (product plane only) |
| Each card's stage badge | The project's `phase` in its `docs/project.toml` ([phases](../../standards/docs/product-lifecycle.md#phases)): `planned`, `building`, `preview` and `live` show as themselves, `promoted` as Live, `on-hold` as Paused, and a `retired` project leaves the site |
| Each card's words, link and rank | That product's own `docs/public.toml` (below) |
| Each card's icon | The jimhillr favicon system, `docs/favicon.svg` ([favicons](../../design_system/docs/favicons.md)), or a plain tile with the initial until a product has one |
| The sponsor button | The portal's [apps.toml](../../sponsor/apps.toml): an app with the same project and URL |

It writes `index.html`, `404.html`, `index.md` and `llms.txt` for agents,
`robots.txt`, `sitemap.xml`, `_headers`, the status files (`/livez`,
`/readyz`, `/startupz`, `/healthz`, `/infoz`) and `icons/`; the shared
deploy task adds `/version.json`.

## `docs/public.toml`

A product joins the site by adding `showcase = true` to its
`docs/project.toml`; the build fails if that project isn't in the product
plane, has no `phase` or has no `docs/public.toml`. Product-plane projects that aren't part
of Jim's free app suite (sparkhill's Blue Eel and Spark Hill, Jim
2026-12-08) leave it out and keep no `public.toml`, unless they set
`profile = true` to appear only on Jim's profile site (`me`, which shows
Blue Eel), which this site ignores. The card is one file
per product, owned by the product, so parallel PRs never touch a shared
list.

```toml
[[listing]]
name = "Bear Down"                    # up to 40 characters
tagline = "Which games to root for..." # up to 110: what it does, for a visitor
next = "Live scores and..."           # up to 110: the roadmap, in one line
url = "https://bear-down.jimhillr.com"  # optional; https, never a forge
icon = "docs/favicon.svg"             # optional; an .svg inside the project
rank = 1                              # optional; lower first, then by stage and name
```

A project with two things people use would have two `[[listing]]` tables.

Customer words only: no internal names, no links to the repo or any forge
(applications never link to GitHub). Say "sponsor", never "donate" or
"tip".

## Develop

```bash
mise run ci        # fmt, clippy, build, tests
mise run release   # prerender into dist/
mise run dev       # build dist/; serve it with `mise run dev` in ../www_worker
```

What the site promises is in [../docs/requirements.md](../docs/requirements.md).
[tests/live.rs](tests/live.rs) checks it on the live site after each deploy; by hand:

```bash
BASE_URL=https://www.jimhillr.com cargo test --test live -- --ignored
```
