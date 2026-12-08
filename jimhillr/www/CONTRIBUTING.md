# Contributing to www

## Getting Started

Install the tools with `mise install` in this folder (see the root
AGENTS.md "Dev commands"), then `mise run dev` builds the site into
`dist/` and serves it on <http://localhost:8080>. `mise run ci` runs
everything CI checks.

## Changing what the site says

- A product's card: edit that product's `docs/public.toml` (format in
  [README.md](README.md)). A project with `showcase = true` in its
  `docs/project.toml` and without one fails the build.
- The page's own words (hero, promises, money): `src/pages.rs`.
- The look: `assets/style.css`.

## Code layout

- `src/catalog.rs`: finds the showcased product-plane projects and reads their
  listings, icons and sponsor links.
- `src/pages.rs`: the Dioxus components and the HTML document around them.
- `src/site.rs`: writes every file the Pages project serves.
- `src/main.rs`: the `www` command, which only reads its flags.
- `tests/site.rs`: builds the whole site from the repository and checks it.

## Rules this site keeps

- Every word is in the HTML; the site ships no JavaScript.
- No link to GitHub or any forge (AGENTS.md, "Applications never link to
  GitHub").
- Say "sponsor", never "donate" or "tip".
- Run `mise run ci` before a PR. Deploys only happen from `main`.
