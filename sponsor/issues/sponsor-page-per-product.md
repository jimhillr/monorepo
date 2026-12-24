---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Each product stands on its own"
order: 80
added: 2026-12-24
---

Give each product its own sponsor page ([standards decision 0055](../../standards/docs/decisions/0055-each-product-stands-on-its-own.md) item 6): the portal's page and checkout start become a library a product's API Worker mounts at `/sponsor` on its own host, in its own look, with its name from `docs/product.toml`. One Stripe account stays behind every page. Each page carries the line "<product> is one of the jimhillr apps. Sponsorships pay for all of them for now." (Jim, 2026-12-08: never claim money goes only to the chosen app), and an eval checks the line is there. `sponsor.jimhillr.com` stays as the suite's page. Find out whether Stripe Checkout can show a product's name and logo per session. This turns on no live key.
