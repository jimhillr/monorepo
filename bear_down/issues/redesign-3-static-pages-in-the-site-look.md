---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Redesign"
order: 20
added: 2026-12-20
---

Give the standings, injuries, stats, help and money pages the app's look ([decision 0021](../docs/decisions/0021-one-menu-and-a-place-for-everything.md), parts 3 and 5). Today `cli/src/chrome.rs` wraps them in the name, the menu and the footer, in the design system's plain system-color style (`pages.css`). Link the design system's tokens, fonts and Bear Down's theme from them (`bear_down page --site` knows the hashed paths `dx bundle` wrote), draw the masthead as the app does, set the team's color variant on `/stats/<team>`, and follow the fan's light or dark choice (the design system's head script is a file, so the CSP still needs no inline script; with script off the pages follow the device). Style the tables as the app's calibration tables. On Injuries, open the game the address names (`/injuries#chi`) and close the others in `<details>`, so the page is one game long instead of sixteen (32,869 px on a phone today). Keep the pages readable with JavaScript off and linking nothing off the site (their CLI tests), and add them to `tests/accessibility.spec.ts` on the live site.
