---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2027-01-01
---

A link to the cookbook shared in chat shows its title and description but no picture: `web/src/site.rs` writes every Open Graph tag of WEB-108 in [web.md](../../standards/docs/web.md) except `og:image`, and `twitter:card` is `summary`. Draw one 1200 by 630 card for the site in its own theme (natively, in Rust, at release or as a committed file), serve it from `web/public/`, name it in `og:image` on every page and switch to `summary_large_image`. Google's recipe results also ask for a photo of the dish (`image` in the Recipe JSON-LD); that waits until there are photos of our own.
