# 0003. A website where people read the books, with the pictures brought from Git LFS at deploy

- Status: Proposed (Jim approves it with the PR that adds the site)
- Date: 2026-12-28
- Deciders: Jim
- Number: project-local (psy_ents)
- Asked by: Jim, 2026-12-28: "Can we make a website for psy ents and link
  to it from my personal page? The site should talk about the project and
  have an interactive flip book so people can read the latest versions.
  Ensure there is a copyright for the current year on there."

## Context

Twenty books are finished and nobody outside the repo could read one. Their
page pictures come to about 37 MB. The repo takes at most 10 MiB of ordinary
files in one change (BIG-003), so the pictures belong in Git LFS (forge
decision 0021), and CI checks out no LFS files.

## Decision

1. **A prerendered site at `psy-ents.jimhillr.com`** ([../../site/](../../site/README.md)):
   Rust and Dioxus at build time, like Jim's personal site. Every word and
   picture is in the HTML, so a book reads without JavaScript.
2. **The flip book is our own small Rust and WebAssembly program**, about
   45 KB over the wire. It turns the pictures already on the page into a
   book: one page on an upright phone, two facing pages elsewhere. It loads
   only the pages near the one being read.
3. **"Latest version" is per book, and older ones stay.** `site/books.toml`
   lists each book's editions, newest first: version 4 for the books
   painted so far, version 3 for the rest. A new edition is one word there
   and one new picture pack. A picker under the title offers the older
   ones (Jim, 2026-12-29: "We should probably have a version picker"), each
   on its own page, such as `/books/climbing/v2`. The book's own address is
   always the newest, and search engines are sent there. Version 1 has books
   1 to 11, version 2 books 1 to 16, version 3 all 20.
4. **A book's pictures are one zip in Git LFS**, cut from its booklet PDF,
   which has the same layout in every version. The deploy reads them from
   the LFS store's bucket with the token it already has, checks each one
   against the SHA-256 in git, and stops if any picture is missing.
5. **The newest edition can be downloaded** (Jim, 2026-12-29: "you can just
   make them, commit them and have them be downloadable on the website"):
   a PDF to read and a booklet to print, the book's own files in
   `<edition>/books/`. They come from the LFS store like the pictures.
   Older editions have none, so a deploy brings 40 PDFs, not 100.
   Cloudflare Pages serves no file over 25 MiB, and the build stops at one.
6. **We collect nothing.** The readers are small children: no analytics, no
   cookies, no sign-in, nothing from another company.
7. **We say how the books are made**, AI included, on the home page.

## Options for the pictures

- **Read the LFS bucket at deploy (chosen).** No new permission. The deploy
  token can already read and write R2.
- **The LFS store's CI door** (`forge-lfs.jimhillr.com/ci`). Cleaner, but it
  needs `id-token: write` on the shared deploy workflow, for every project.
  Move to it if the deploy token ever loses R2.
- **Ordinary files in git.** Over the size limit, and in the history forever.

## Copyright and AI-made pictures

Findings, 2026-12-28, not legal advice. This settles what
[0002](0002-v4-ai-art-pipeline.md) left open under Downsides.

- **United States.** The Copyright Office registers only what a person
  authored, case by case. It says prompts alone don't give enough control
  ([report, part 2, January 2025](https://natlawreview.com/article/usco-releases-part-2-its-report-copyright-and-artificial-intelligence)).
  An application must disclose AI-made material that is more than trivial
  and say what the person did
  ([guidance, 88 FR 16190](https://www.federalregister.gov/documents/2023/03/16/2023-05321/copyright-registration-guidance-works-containing-material-generated-by-artificial-intelligence)).
  So Jim's own choices (the plan, the selection and the arrangement of the
  books) are the likely part to be covered. Pictures a model painted, and
  words or drawings an AI wrote, may not be.
- **The copyright line** is true for the parts a person authored, and is
  what Jim asked for. It doesn't claim the AI-made parts are protected.
- **Stores.** Amazon KDP requires the publisher to declare AI-generated
  text, images or translations, cover and interior, even after heavy
  editing ([Authors Guild](https://authorsguild.org/news/amazons-new-disclosure-policy-for-ai-generated-book-content-is-a-welcome-first-step/)).
  Check each other store's rule before selling there.
- **Before selling a book:** a lawyer's answer on registration, and on the
  name ([names/psy-ents.md](../names/psy-ents.md)).

## Cost at scale

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (one site, 20 books) | $0 | One Pages project of the account's 100; about 1,650 files of 20,000; LFS storage about 0.6 GB for a full round of PDFs, of R2's free 10 GB | A few minutes for each new edition |
| 5x (five series) | $0 | About 8,000 files a site; LFS storage about 3 GB for each round of new editions, so two or three rounds fit in R2's free 10 GB, then about $0.05 a month for each more | The same for each book |
| 100x | $0 to $1 | R2 storage after many rounds of editions; Pages serves static files without a request limit | Packing becomes a CI job, and a site near 20,000 files drops its oldest editions |

## Downsides

- Each deploy brings about 0.6 GB of PDFs once all twenty are painted. R2
  charges nothing for reading them out, but the step takes longer.
- The deploy step reads a bucket another project owns. If the store changes
  its key layout, the deploy fails loudly, and this site's code must follow.
- Anyone can save the pictures. That is true of any page people can read.
- The year in the copyright line is the last deploy's. Weekly CD redeploys
  every Sunday and on 1 January, so it can lag by a few hours at New Year.
