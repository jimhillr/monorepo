---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-23
---

Bring Blue Eel's first visit under SPRK-013's 600 KB of JavaScript and wasm, compressed. On 2026-12-23 (deploy 7458587) https://blue-eel.jimhillr.com/ downloads 1,120 KB: the wasm is 1,095 KB as served with brotli (3.2 MB raw), plus 23 KB of JavaScript. [Splitting the experts' pages out again](blue-eel-experts-lazy-bundle.md) is not enough by itself: with that split on, the same morning (deploy d4facc0), the first visit was still 815 KB. The `first-load-weight` eval has failed since its warning period ended on 2026-12-15 (`WARN_UNTIL` in `blue_eel/e2e/speed.spec.ts`), but a failed smoke test only warns and SPRK-013 is a should, so the deploy stays green. Two more things to do besides the split. (1) Compress harder: the same file is 829 KB at brotli level 11, 24% less than Cloudflare's on-the-fly brotli sends, so check whether the site can serve a file compressed at release (Pages may not; the Worker that serves the site from user feedback phase 6 may). (2) Find what else a learner never needs (`twiggy top` on the release wasm: My class and schools, guardian pages, grants, help) and move it out of the first file. If 600 KB can't hold, ask Jim to change the number in SPRK-013. Done: `first-load-weight` passes against the live site. Found by the blueeel actor ([report](../docs/audits/2026-12-23-blueeel-requirements-reality.md)).
