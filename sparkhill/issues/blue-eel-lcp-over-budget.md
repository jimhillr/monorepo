---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Blue Eel's largest paint misses the WEB-303 lab budget of 2.5 s on mobile: Lighthouse 12 (default mobile emulation, median of three) put LCP at 2.88 s on `/` and 2.86 s on `/letter`, for a `main` build served the way Pages serves it. The LCP element is the home page's `h1` "Blue Eel", and 84% of the time is render delay: nothing is drawn until the 1.1 MB wasm has downloaded, compiled and run, because `index.html` has an empty `<div id="main">`. The score itself passes (95, WEB-302). Fix it by putting the home page's heading and Begin link, or a styled loading state, in `index.html` so the first paint is the real content (WEB-306), and by building for size ([blue-eel-release-profile-for-size](blue-eel-release-profile-for-size.md)), which alone brought LCP to 2.40 to 2.56 s. Done when three Lighthouse mobile runs on `/` and `/letter` all show LCP at most 2.5 s. Evidence: [the perf-budget audit](../docs/audits/2026-11-29-performance-perf-budget.md). The blank first paint is also part of blue-eel-web-standard-agent-files (from the live-ux audit); this issue is the measured budget miss.
