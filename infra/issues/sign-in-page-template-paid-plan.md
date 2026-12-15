---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Sign-in page in the www look"
added: 2026-12-15
---

`account.jimhillr.com` is verified in Auth0 and serves sign-in, but the www-look page template (`src/stacks/login_page.html`) needs a paid Auth0 plan: the Free plan answered "402 Payment Required" when Infra Apply set it on 2026-12-15 ([run](https://github.com/jimhillr/monorepo/actions/runs/49568928980)). It is off (`CUSTOM_DOMAIN_VERIFIED = false` in `src/stacks/auth0_branding.rs`): Jim chose to stay on Free on 2026-12-15, over Essentials at about $35 a month. If that changes, add its budget under `cost/budgets/` (cost decision 0002), set the flag back to true, and screenshot the live page in light and dark on a phone and a desktop. The theme and branding colors already apply on the Free plan.
