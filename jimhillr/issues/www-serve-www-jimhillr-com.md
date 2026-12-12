---
kind: todo
priority: backlog
tags: [agent-generated]
epic: jimhillr site
order: 10
added: 2026-12-08
---

Finish serving the public jimhillr site ([www](../www/README.md)) at `www.jimhillr.com`, Jim 2026-12-08: "it will be served eventually at www.jimhillr.com". Done: the apex 301s to www (Jim, 2026-12-09; [zones.rs](../../infra/src/stacks/zones.rs)), the edge Worker [www_worker](../www_worker/README.md) serves www through a Workers route, and `SITE_URL` and `DEPLOY_URL` name it (edge flags phase 1, 2026-12-12). Left: add cd evals that www loads with a valid certificate and the apex answers 301 to it, and list the zone in [docs/isolation.md](../docs/isolation.md) (the first of www and me to do so adds the `jimhillr-com-zone` shared resource, owner infra, to `SHARED` in chores/src/isolation.rs and the table in standards/docs/project-isolation.md). Also switch `SPONSOR_URL` and `ME_URL` to their custom domains as they are routed (`ME_URL`: https://me.jimhillr.com). The old jimhillr-www.pages.dev address goes with its Pages project ([www-retire-pages-project.md](www-retire-pages-project.md)).
