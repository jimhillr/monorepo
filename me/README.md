# me

Jim Hill's personal site: who Jim is, what he cares about and builds, and
his resume. It replaced the old Netlify site at `jimhillr.com` (and `www`,
`me` and `app`), rebuilt here; Netlify was retired on 2026-12-19.

- Live: <https://me.jimhillr.com> (`app.jimhillr.com` redirects there;
  <https://jimhillr-me.pages.dev> serves the same site)
- User guide: [docs/user/README.md](docs/user/README.md)
- How the content files are written: [docs/content-format.md](docs/content-format.md)

## How it works

- `content/home.md` and `content/resume.md` hold every word on the site, in
  a small Markdown format.
- `src/pages.rs` turns them into pages with Dioxus components, and
  `dioxus-ssr` renders each page to static HTML at build time. The site
  ships no JavaScript and no wasm, so it is fast and readable by any
  crawler or agent (WEB-201).
- `src/site.rs` writes the build: the pages, a Markdown copy of each
  (`/index.md`, `/resume.md`), `robots.txt`, `sitemap.xml`, `llms.txt`,
  `_headers` and the status files `/livez`, `/readyz`, `/startupz`,
  `/healthz` and `/infoz` (deploy decision 0002). The deploy adds
  `/version.json`.
- `assets/` holds the stylesheet, favicon and images, copied as they are.

## Tasks

| Task | What it does |
| --- | --- |
| `mise run ci` | fmt, clippy, build and tests |
| `mise run dev` | build into `dist/` and serve it on port 8080 |
| `mise run release` | prerender the site into `dist/` |
| `mise run deploy` | release, then upload `dist/` to the Pages project `jimhillr-me` (CI on `main` only) |

Deploys happen only from `main`, through `mise-projects.yml`, never by
hand (risk decision 0003).
