---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

A team's guide is now a page of its own (`/teams/DET`, `cli/src/team_pages.rs`), so a link shared from the site shows the right team before the app runs and in its preview. Two kinds of link still first paint the Bears:

- **Links shared before that**, `/?team=DET`. The app moves them to `/teams/DET` once it starts, but Cloudflare Pages' `_redirects` can't match a query, so the HTML is still the front page's. A redirect rule on the `jimhillr.com` zone (`infra`, 10 are free) that sends `/` with a known `team` to `/teams/<team>`, keeping the rest of the query, fixes the first paint and the preview.
- **Another team's schedule and watch plan**, `/schedule?team=DET` and `/watch?team=DET`, which open on the Bears' prerendered page. Either write those per team too (62 more pages) or leave them, since the guide is the link the team picker makes.
