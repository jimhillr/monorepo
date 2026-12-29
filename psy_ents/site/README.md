# psy_ents/site

The Psy-Ents website: what the project is, and every book as a flip book
people can read.

- Live: <https://psy-ents.jimhillr.com>
- User guide: [../docs/user/README.md](../docs/user/README.md)
- Why it is built this way: [decision 0003](../docs/decisions/0003-website-and-flip-book.md)

## How it works

- `books.toml` says which edition of each book is on the site.
- The words come from that edition's `manuscripts/books.json`. The page
  pictures come from `books/<slug>.zip`, a Git LFS file.
- `src/` prerenders every page with Dioxus. Every picture and verse is in
  the HTML, so a book reads without JavaScript.
- `reader/` is the flip book, compiled to WebAssembly. It makes the same
  pictures turn. `turn.rs` holds the motion and is tested without a browser.
- CI has only the pictures' LFS pointers. `release` builds without them, and
  `deploy:data` brings them from the LFS store and checks their SHA-256.

## Putting a new version of a book on the site

1. Change the book's `edition` in `books.toml`.
2. `mise run pack -- <slug> <its -booklet.pdf>`, such as
   `mise run pack -- storm ../v4/books/storm-psy-ents-booklet.pdf`.
3. Commit both files. The next deploy shows the new book.

## Tasks

| Task | What it does |
| --- | --- |
| `mise run ci` | fmt, clippy (the flip book for WebAssembly too) and tests |
| `mise run dev` | build into `dist/` and serve it on port 8080 |
| `mise run pack` | cut a booklet PDF into a book's page pictures |
| `mise run release` | build the flip book and prerender into `dist/` |
| `mise run deploy` | bring the pictures and upload (CI on `main` only) |
