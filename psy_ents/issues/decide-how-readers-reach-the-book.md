---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The books are served nowhere. psy_ents is a `product` (decision 0019), and [decision 0029](../../standards/docs/decisions/0029-product-promotion-path.md) says every project starts on `<name>.jimhillr.com`, but `psy-ents.jimhillr.com` isn't in `infra` or any deploy task. The [user guide](../docs/user/README.md) sends readers to the repo on GitHub to read two early Marp decks of two lines each, and never mentions the twenty finished [version 3 books](../v3/books/README.md) (final since 2026-12-23). That breaks two of Jim's rules in [AGENTS.md](../../AGENTS.md): "GitHub is only a forge" and "Applications never link to GitHub". Put the choice to Jim, each option $0:

- A. Publish the version 3 books on a small static site at `psy-ents.jimhillr.com`: a page per book with its cover and its spreads, and the PDFs to print. A few small PRs, an entry in `standards/resources.toml` and `docs/cost.toml`. In the product's own name and look ([standards decision 0055](../../standards/docs/decisions/0055-each-product-stands-on-its-own.md)). It says nothing of AI-made art until version 4 ([v4-art-copyright-and-disclosure](v4-art-copyright-and-disclosure.md)).
- B. Wait for version 4: the guide says the books are made but not published, and stops offering GitHub as a place to read them. One docs PR; `docs/project.toml` stays `building`.

He has asked to keep psy_ents off the public jimhillr site (`showcase = false`, 2026-12-08), so ask before anything is public. Settle [two-early-decks-keep-or-retire](two-early-decks-keep-or-retire.md) in the same question. Found by [the small_products audit](../docs/audits/2026-11-29-small_products-requirements-reality.md); re-checked by [the live-ux audit](../docs/audits/2026-12-19-small_products-live-ux.md).
