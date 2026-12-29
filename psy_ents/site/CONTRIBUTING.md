# Contributing to psy_ents/site

## Getting Started

Run `mise install` in this folder (see the root AGENTS.md "Dev commands"),
then `git lfs pull --include 'psy_ents/site/books/**'` for the pictures and
`mise run dev` to serve the site on <http://localhost:8080>. `pack` also
needs poppler (`pdftoppm`) and ImageMagick (`convert`).

## Rules this site keeps

- A book reads without JavaScript. The flip book only adds to the page.
- Nothing about a reader is collected, stored or sent. They are children.
- No link to a code forge (AGENTS.md).
- Orange is only for science and purple only for pretend, as in the books.
- `wasm-bindgen` in `reader/Cargo.toml` and `wasm-bindgen-cli` in
  `mise.toml` are the same version.
