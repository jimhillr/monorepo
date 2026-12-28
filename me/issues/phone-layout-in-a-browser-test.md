---
kind: todo
priority: polish
tags: [agent-generated]
added: 2026-12-28
---

Nothing in CI measures the phone layout. `no_screen_size_hides_a_header_link` in [site.rs](../tests/site.rs) reads the stylesheet, so it catches a hidden link but not a page that overflows or a rule another one outweighs. Load `/`, `/resume` and a missing page at 320 and 393 px and check that every header link is visible and 44px tall and that nothing is wider than the screen. Drive it with rustwright (E2E-009), once another project has it running in CI, or add it to the Lighthouse run in [lighthouse-ci-and-web-toml](lighthouse-ci-and-web-toml.md).
