# my_lang: requirements against reality

- Actor: small_products
- Audit: requirements-reality
- Target: my_lang
- Date: 2026-11-29
- Commit: `6f0590f` (GitHub mirror of `main`)

## Since last look

First look. No actor has audited my_lang before. The small products actor
picked my_lang over bogan (first in its scope) because bogan has no code
and no requirements yet, which its own `first-version-phase-1-requirements`
issue already tracks, so a requirements-reality audit of bogan would find
nothing new.

## Scope

- `docs/requirements.md` (LANG-001 to LANG-004) and every eval in
  `evals.toml`, each `filter` matched against the test names in `src/` and
  `tests/`, and each named test read for what it actually asserts.
- The README, the user guide and the five open issue files.
- The real binary: LLVM 18 installed in the sandbox, `cargo build` and
  `cargo test` (all 131 tests pass), then about 35 small programs run
  through `my_lang run` and `my_lang build`, one per Accept clause and per
  edge case.
- The eval results and verdicts on the `evals-results` branch (read only).

## Findings

1. **A call with the wrong number of arguments runs and returns garbage
   (LANG-002, fix, priority).** `function add(a, b) { a + b } function main()
   { add(1) }` prints `140728068099025` under `run`; `one(1, 2, 3)` for a
   one-parameter `one` prints `1`. `compile_call` never checks arity, and
   `JitRunner::new` never verifies the module, though `aot.rs` does:
   `my_lang build` rejects the same program with "Incorrect number of
   arguments passed to called function". Running invalid IR is undefined
   behavior, which also undercuts the SAFETY comment on the crate's only
   `unsafe` block. No end user is at risk (it is a local tool running the
   user's own program), so this waits for the harvest.
   [call-arity-unchecked.md](../../issues/call-arity-unchecked.md)
2. **Recursion aborts the process (LANG-002, fix).** `function main() {
   main() }` prints "thread 'main' has overflowed its stack" and exits 134.
   With no `if`, every recursion is infinite, and self-calls are the only
   recursion possible (calls must go to functions defined earlier).
   [recursion-overflows-stack.md](../../issues/recursion-overflows-stack.md)
3. **Arithmetic overflow wraps silently.** `9223372036854775807 + 1`
   prints `-9223372036854775808`, status 0: the "silently wrong program"
   LANG-002's why warns about, but not in its Accept line.
   [integer-overflow-wraps.md](../../issues/integer-overflow-wraps.md)
4. **Duplicate declarations and parameters are accepted.** Two `a`
   functions: the first wins and the second is renamed by LLVM. `main(a,
   a)` with `1 2` gives `2`.
   [duplicate-names-accepted.md](../../issues/duplicate-names-accepted.md)
5. **LANG-002's evals don't check that the error names the problem.** The
   lexer evals check only for `Token::Illegal` (and `test_integer_overflow`
   pins `Illegal('0')`, the unhelpful output itself); the parser and JIT
   parse-error evals check only `is_err()`; `error-messages` formats an
   error it built by hand. The requirement is about the message, so these
   evals stay green if the message regresses.
   [lang-002-evals-check-messages.md](../../issues/lang-002-evals-check-messages.md)
6. **`my_lang build` has no requirement and no eval.** The AOT compiler and
   `build` are shipped and documented, and `tests/aot_tests.rs` and the
   `build_*` CLI tests exist, but no eval names them.
   [build-has-no-requirement.md](../../issues/build-has-no-requirement.md)
7. **"Up to 8 arguments" is untested past 2.** No test calls a function
   with more than two arguments, so six of the nine arms of the `unsafe`
   dispatch in `JitRunner::call` never run in CI. (A manual run with 8
   works: `36` for 1..8.) The eval's description says "up to 4".
   [eight-argument-calls-untested.md](../../issues/eight-argument-calls-untested.md)
8. **LANG-004 contradicts an open fix.** LANG-004 requires string literals
   to compile to a pointer, and its `ir-string-literal` eval pins that,
   while `string-literal-compiles-to-a-pointer.md` says to reject them.
   [lang-004-string-clause.md](../../issues/lang-004-string-clause.md)
9. **LANG-003's promise isn't what its evals check.** A `function` can call
   an `input` or an `output` (`r() + 1` with `input r() { 5 }` gives `1`).
   The eval only checks `return` inside `input`. Enforcing it is a language
   choice, so the issue gives Jim two options.
   [purity-not-enforced.md](../../issues/purity-not-enforced.md)

## Smaller notes

- **Coverage is 0% and can't rise under today's rules.** All 883 stored
  results are `ci`-stage passes; every requirement is `unknown` ("no
  production-stage results yet"). my_lang has no release and its `deploy`
  is an `echo`, so its `cd`-stage trycmd evals never run. Tracked by
  `issues/eval-engine-phase-2-trycmd-script.md` and
  `deploy/issues/cli-uat-trycmd-transcript-tests-help.md` (below). The triage rule
  in `standards/docs/evals.md` ("Unknown, for a `must`" gets
  `eval-<id>-unproven.md`) has filed no such issue for my_lang, or for any
  project: worth a look by the requirements actor.
- `docs/requirements.md` still says it is "a first guess at Jim's intent",
  and the eval-engine phase 2 issue says the file needs Jim's approval. No
  commit shows that approval. The harvest MR can ask him.
- Unreachable statements after a `return` are accepted without a warning
  (`return 1; 2` gives `1`).
- The README's macOS step exports `LLVM_SYS_180_PREFIX`; the build reads
  `LLVM_SYS_181_PREFIX` (the user guide has it right).
- The README's lexer example uses `while let token = ...`, an irrefutable
  pattern that loops forever if `Eof` handling changes; `loop` with a
  `break` reads better.
- `ir-end-to-end`'s filter `test_e2e_` also matches the four
  `test_jit_e2e_*` tests, so they count for LANG-004 as well as LANG-001.
- `i64::MIN / -1` also traps (SIGFPE), already in the divide-by-zero fix.
- No Python in my_lang, bogan or psy_ents. Elsewhere on `main`:
  `forge/ci/gate.py`, `forge/ci/audit_scope.py`, their two tests, and
  `docs/reviews/demo-recorder/tts/kokoro_tts.py`. Only `gate.py` has an
  issue (`forge/docs/issues/forge-phase-1-chores-ci-lint.md`).

## Already tracked

- Divide by zero crashes: `divide-by-zero-crashes.md` (confirmed: exit
  136; fixed 2026-12-12, now a "division by zero" error).
- Parse errors show Rust debug output and no position:
  [readable-parse-errors.md](../../issues/readable-parse-errors.md)
  (confirmed for `@`, an unterminated string and a 20-digit number).
- A string literal gives a pointer:
  [string-literal-compiles-to-a-pointer.md](../../issues/string-literal-compiles-to-a-pointer.md)
  (confirmed).
- `cd`-stage trycmd runs and a `--help` transcript:
  `issues/eval-engine-phase-2-trycmd-script.md`,
  `deploy/issues/cli-uat-trycmd-transcript-tests-help.md`.

## Not checked

- macOS (only Linux x86_64 was run).
- The user guide step by step (that is the `user-docs` audit, next in this
  actor's list for my_lang); it matched every behavior probed here.
- `cargo audit` and the threat model (the `risk` audit).
