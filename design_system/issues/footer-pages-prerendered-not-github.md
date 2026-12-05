---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

SiteFooter's links must not send people to GitHub (Jim, 2026-12-05: "Our footer should not link to GitHub repos. It should prerender an easy to read version at build time and serve that statically."). Today pane and bear_down point About, Privacy and Help at their user guide on GitHub and Source at the repo tree. Instead, render each app's footer pages (About, Privacy, Help, and a plain Source or credits page) at build time into easy-to-read static HTML the app serves on its own origin (`/about`, `/privacy`, `/help`), from its `docs/user/README.md` and `docs/privacy.toml` with the design system's styles, the way the standard privacy page (`design_system_privacy`) is built. Then point FooterLink's helpers and every app's footer at those paths. Done when no app's footer links to github.com and each page works without JavaScript.
