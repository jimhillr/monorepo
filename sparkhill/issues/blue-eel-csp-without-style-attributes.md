---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-22
---

Take `style-src-attr 'unsafe-inline'` out of Blue Eel's Content Security Policy ([_headers](../blue_eel_cloudflare/_headers), threat SPK-T15 in [threat.toml](../docs/threat.toml)), now that `'unsafe-eval'` is gone (Blue Eel's JavaScript is module files, `blue_eel/src/device.rs`). About 430 `style:` attributes in 30 files under `blue_eel/src` set `style=""` on elements. Move them to classes in `blue_eel/public/assets/app.css` (and `look.css` for the design system look), a few components per PR, until no `style:` is left; then set `style-src-attr 'none'` and let [e2e/csp.ts](../blue_eel/e2e/csp.ts) prove nothing breaks. Styles set from JavaScript (`el.style.x = ...` in `canvas.js` and `bevy.js`) are CSSOM, which the policy allows, so they can stay. Values that change at run time (a width from a number) need a class per value or a CSS custom property set from a module file.
