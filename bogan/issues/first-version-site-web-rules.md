---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Bogan first version / Phase 2: the catalog site"
order: 35
added: 2026-11-29
---

Add to the catalog site's work (`first-version-phase-2-catalog-site.md`) what the repo rules ask of a new site, which the issue and the [product brief](../docs/plans/2026-11-product-brief.md) leave out. 1) [web.md](../../standards/docs/web.md): a new site starts with no baseline, so from the first deploy it is listed for WEB-401, its pages are prerendered with content in the HTML, and it serves `robots.txt`, `sitemap.xml` and `/llms.txt` (WEB-202) and JSON-LD (WEB-205: `Product` with an `Offer` whose `url` is the seller's buy link, and `Organization` or `Person` for sellers), within the WEB-3xx budgets. 2) The address: [decision 0029](../../standards/docs/decisions/0029-product-promotion-path.md) (accepted the same day as the brief) starts every project at `<name>.jimhillr.com`; until the zone in decision 0031 exists the site is `jimhillr-bogan.pages.dev`, so add bogan to the jimhillr.com plan's site list and give its pages a canonical link. 3) Outbound buy links are marked as leaving Bogan and use `rel="nofollow noopener"` (the 2026-11-28 review's recommendation 5). Found by the small_products actor: [audit report](../docs/audits/2026-11-29-small_products-requirements-reality.md).
