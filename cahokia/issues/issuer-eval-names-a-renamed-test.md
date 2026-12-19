---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

The `issuer-trailing-slash` eval (CAHO-003) runs `cargo` filter `test_auth0_domain_has_trailing_slash`, but that test is now `test_auth0_urls_built_from_domain` in `web/src/main.rs`. CI runs are partial, so an eval that matches no test is skipped rather than recorded: its last result is 2026-11-30, and the only signal is an EVL-003 warning in `evals check`. Point the filter at `test_auth0_urls_built_from_domain`. Found by the [requirements-reality audit](../docs/audits/2026-12-05-cahokia-requirements-reality.md#2-the-issuer-eval-has-not-run-since-2026-11-30).
