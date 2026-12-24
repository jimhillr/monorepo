---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

psy_ents is a `product` (decision 0019), and [decision 0029](../../standards/docs/decisions/0029-product-promotion-path.md) says every project starts on `<name>.jimhillr.com`, but the book is served nowhere: `psy-ents.jimhillr.com` and `jimhillr-psy-ents.pages.dev` don't exist in `infra` or any deploy task, and the [user guide](../docs/user/README.md) sends readers to the repo on GitHub, where each story shows as one long page under a table of slide settings. Since 2026-12-06 that reading path also breaks two of Jim's rules in [AGENTS.md](../../AGENTS.md): "GitHub is only a forge" (no GitHub-hosted docs for products) and "Applications never link to GitHub". Without a site it also can't have production-stage evals or meet the traction and web gates (G3, G12). Put the choice to Jim with each option's cost:

- A. Build each deck to HTML with the Marp CLI (already on the tech radar) in the docs `deploy` task and publish it as the `jimhillr-psy-ents` Pages project on `psy-ents.jimhillr.com`, then rewrite the guide's "Getting started" to send readers there and nowhere on GitHub: $0 on Cloudflare's free plan (a direct upload with `wrangler pages deploy`, like the other sites, so it uses none of the 500 Pages builds a month in `standards/radar/limits.toml`), a few small PRs of Claude Code effort; adds an entry to `standards/resources.toml` and `docs/cost.toml`. Fix [deck-title-and-lang](deck-title-and-lang.md) and [picture-book-page-size](picture-book-page-size.md) first.
- B. Record psy_ents as a writing project with no readers yet until the first story is finished: the guide stops offering GitHub as a place to read the book and says it isn't published, and `docs/project.toml` stays `building`: $0, one docs PR. (The earlier option "keep reading it on GitHub" no longer fits the 2026-12-06 rule.)

Found by [the small_products audit](../docs/audits/2026-11-29-small_products-requirements-reality.md); re-checked by [the live-ux audit](../docs/audits/2026-12-19-small_products-live-ux.md), which found no deployed surface to walk.
