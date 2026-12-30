# psy_ents/site

The Psy-Ents website: what the project is, and every book as a flip book
people can read.

- Live: <https://psy-ents.jimhillr.com>
- User guide: [../docs/user/README.md](../docs/user/README.md)
- Why it is built this way: [decision 0003](../docs/decisions/0003-website-and-flip-book.md)

## How it works

- `books.toml` says which editions of each book are on the site, newest
  first. `/books/<slug>` is the newest, and each older one has its own page,
  such as `/books/climbing/v2`. The version picker links them.
- The words come from the edition's `manuscripts/` folder. The page pictures
  come from `books/<edition>/<slug>.zip`, a Git LFS file of about 2 MB.
  Picking a version loads only that version's pictures.
- The newest edition's page offers its two PDFs, from
  `../<edition>/books/<book>/`: `-spreads.pdf` to read and `-booklet.pdf`
  to print. Also Git LFS files, about 14 MB each.
- `src/` prerenders every page with Dioxus. Every picture and verse is in
  the HTML, so a book reads without JavaScript.
- `reader/` is the flip book, compiled to WebAssembly. It makes the same
  pictures turn. `turn.rs` holds the motion and is tested without a browser.
- CI has only the LFS pointers. `release` builds without the pictures and
  PDFs, and `deploy:data` brings them from the LFS store and checks their SHA-256.

## Putting a new version of a book on the site

1. Put it first in the book's `editions` in `books.toml`. The others stay,
   and people can still pick them.
2. Put its `-spreads.pdf` and `-booklet.pdf` in `../<edition>/books/<book>/`.
   They are the downloads, and each must be under 25 MiB.
3. `mise run pack -- <slug> <edition> <its -booklet.pdf>`, such as
   `mise run pack -- storm v4 ../v4/books/05-go-storm-chasing/05-go-storm-chasing-booklet.pdf`.
4. Commit them all. The next deploy opens the book on the new version.

## Tasks

| Task | What it does |
| --- | --- |
| `mise run ci` | fmt, clippy (the flip book for WebAssembly too) and tests |
| `mise run dev` | build into `dist/` and serve it on port 8080 |
| `mise run pack` | cut a booklet PDF into an edition's page pictures |
| `mise run release` | build the flip book and prerender into `dist/` |
| `mise run deploy` | bring the pictures and PDFs, and upload (CI on `main` only) |
