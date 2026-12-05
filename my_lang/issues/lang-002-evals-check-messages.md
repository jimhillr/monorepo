---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Most LANG-002 evals pass without checking that the error names the problem, which is what LANG-002 promises. `test_illegal_character`, `test_unterminated_string` and `test_integer_overflow` in `src/lexer.rs` only check for a `Token::Illegal`, and `test_integer_overflow` pins `Illegal('0')`, the unhelpful message itself; `test_parser_error_*` only check `is_err()`, `test_jit_parse_error` only matches `ParseError(_)`, and `error-messages` formats a hand-built `ArgumentCountMismatch` instead of one the runner returned. Once [readable-parse-errors.md](readable-parse-errors.md) lands, make each LANG-002 eval assert the message a user sees (through `run_source` or a `tests/cmd/LANG-002-*` transcript, one per Accept item: unknown character, unterminated string, too-large integer, missing bracket, unexpected token), so a message that stops naming the problem turns the eval red. Found by the [requirements-reality audit](../docs/audits/2026-11-29-small_products-requirements-reality.md).
