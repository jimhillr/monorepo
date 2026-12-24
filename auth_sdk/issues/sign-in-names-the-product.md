---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Each product stands on its own"
order: 60
added: 2026-12-24
---

Name the product on sign-in ([standards decision 0055](../../standards/docs/decisions/0055-each-product-stands-on-its-own.md) item 5, stage A, changing standards decision 0027 item 2). `AccountButton` reads **Sign in to <product>** with the note "<product> uses a jimhillr account. You may already have one.", taking the name from `docs/product.toml`. In `infra`, the hosted page's title and text name the product through `${clientName}` and its look becomes neutral instead of the jimhillr site's (`src/stacks/auth0_branding.rs`); this is a credential change Jim approves. Check on Auth0 Free that custom text applies per application before promising it, and say in the PR what Free refused. Sign-in emails stay the shared account's.
