# Contributing to me

## Getting Started

Install the tools with `mise install` in this folder (see the root
AGENTS.md "Dev commands"), then `mise run dev` builds the site into
`dist/` and serves it on <http://localhost:8080>. `mise run ci` runs
everything CI checks.

## Changing what the site says

Edit `content/home.md` or `content/resume.md`; the format is in
[docs/content-format.md](docs/content-format.md). A new card's image goes
in `assets/images/` as WebP, about 256 pixels square, and the build fails
if a card names an image that isn't there.

## Code layout

- `src/content.rs`: reads the Markdown content files.
- `src/pages.rs`: the Dioxus components and the HTML document around them.
- `src/site.rs`: writes every file the Pages project serves.
- `src/main.rs`: the `me` command, which only reads its flags.
- `tests/site.rs`: builds the whole site into a temporary folder and checks it.

## Rules this site keeps

- Every word is in the HTML; the site ships no JavaScript.
- No link to GitHub or any forge (AGENTS.md, "Applications never link to
  GitHub").
- No personal contact details beyond a LinkedIn link unless Jim adds them.
- Run `mise run ci` before a PR. Deploys only happen from `main`.
