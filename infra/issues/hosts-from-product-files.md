---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Each product stands on its own"
order: 22
added: 2026-12-24
---

Take each product's hosts from its `docs/product.toml` ([product identity](../../standards/docs/product-identity.md)) wherever another project writes them out: the `Host` entries in [`zones.rs`](../src/stacks/zones.rs), the web apps, Worker hosts and sign-in addresses in [`stacks/mod.rs`](../src/stacks/mod.rs), and the `name`, `url` and `theme` in [`sponsor/apps.toml`](../../sponsor/apps.toml) (its own PR). Start with Blue Eel. The `out/` files must come out unchanged, which proves the change is safe. Add `../*/docs/product.toml` to each project's `# affected-by:` lines so its CI runs when a product's file changes, and update SUB-003 in [subdomains.md](../../standards/docs/subdomains.md).
