---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Bring the web build toward the WEB-304 size budget. The release wasm is 17.5 MB (about 4.8 MB gzipped) against a first-load budget of 600 KB for JavaScript and wasm (web.md), because `bevy = "0.14.2"` pulls every default feature (3D, PBR, glTF, audio, SSAO) into a 2D UI game, and `[profile.web]` lacks `panic = "abort"`, full `strip` and `codegen-units = 1` from WEB-307, with no `wasm-opt` pass in `standards/scripts/bevy-release.sh` ([live-ux audit](../docs/audits/2026-11-29-controlled_chaos-live-ux.md)). The production console also logs INFO lines for every move. Turn off Bevy's default features and list only what the game uses (UI, text, default font, winit, webgl2, the 2D pipeline, the platform backends), add the WEB-307 settings and wasm-opt, raise the web log level to warn, and record the size before and after in the PR. Keep the desktop and Android builds working (`mise run ci`, smoke script).
