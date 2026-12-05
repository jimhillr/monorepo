# my_lang user-docs audit, 2026-12-05

- Actor: small_products
- Audit: user-docs
- Target: my_lang

Charter: move the younger products toward their first requirements,
evals and users. Rules read:
[product-lifecycle.md](../../../standards/docs/product-lifecycle.md),
[evals.md](../../../standards/docs/evals.md), and "User docs" in
[documentation.md](../../../standards/docs/documentation.md#user-docs).

## Since last look

This actor last looked at my_lang on 2026-11-29
([requirements-reality](2026-11-29-small_products-requirements-reality.md)).
Its issues ([divide-by-zero-crashes](../../issues/divide-by-zero-crashes.md),
[string-literal-compiles-to-a-pointer](../../issues/string-literal-compiles-to-a-pointer.md),
[readable-parse-errors](../../issues/readable-parse-errors.md) and others)
are still open, and the guide now documents each of those behaviours
honestly, so a user is warned about them. Better than then: the guide is
accurate for almost everything it shows.

The audit first picked bogan, but bogan has no code and no user guide yet
(tracked by [bogan/issues/write-user-guide.md](../../../bogan/issues/write-user-guide.md)),
so it moved to my_lang, the next small product with something to walk.

## Scope

The whole [user guide](../user/README.md), followed step by step as a new
user on Ubuntu 24.04: installing LLVM 18 with the guide's apt line,
`cargo install --path .`, `my_lang --version`, every example program, every
operator, `run` with 0, 2, a negative and 9 arguments, `build` with and
without `-o`, every error message the guide lists (each reproduced), every
"Getting help" entry, plus `--help`, a missing file argument and a
non-number argument. The README's install and language sections were read
against the guide.

What matched: every example gives the output the guide says (`42`, `14`,
`-14`, `26`), every listed error message is word for word what the tool
prints, `input` gives 0, `return` in an `input` is refused, a call to a
function defined later fails, and `build` refuses a `main` with
parameters.

## Findings

1. **Argument mistakes don't look like the guide says errors look.**
   clap's `error:` block with exit 2, and an unlisted "too many arguments"
   message; plus "1 were given".
   [guide-usage-errors](../../issues/guide-usage-errors.md)
2. **The likeliest install failure isn't in Getting help.** With the LLVM
   runtime but not `llvm-18-dev`, the build dies in `llvm-sys`'s C
   wrappers, not with "No suitable version of LLVM". A fresh Ubuntu also
   needs `apt-get update` first.
   [guide-missing-llvm-headers](../../issues/guide-missing-llvm-headers.md)
3. **The README's macOS line sets the wrong variable**
   (`LLVM_SYS_180_PREFIX`, the crate reads `181`), and its lexer section
   still lists strings as supported.
   [readme-macos-llvm-prefix](../../issues/readme-macos-llvm-prefix.md)
4. **`5 / 0` prints a meaningless number instead of crashing**, so the
   guide's "Floating point exception" advice is only half true and the
   planned fix must cover constants.
   [literal-divide-by-zero-gives-garbage](../../issues/literal-divide-by-zero-gives-garbage.md)

## Smaller notes

- Assigning the same variable twice (`x = 1; x = 2; x`) works and gives
  `2`; the guide doesn't say whether that's intended.
- "Getting help" says to tell Jim. A user outside the family has no way to
  reach him; that is the repo-wide feedback work below.
- `my_lang` with no command prints help and exits 2; fine, but not shown.

## Already tracked

- Division by a variable zero crashing: [divide-by-zero-crashes](../../issues/divide-by-zero-crashes.md).
- Strings giving a pointer: [string-literal-compiles-to-a-pointer](../../issues/string-literal-compiles-to-a-pointer.md).
- Parse errors in Rust debug form: [readable-parse-errors](../../issues/readable-parse-errors.md).
- Purity not enforced (a `function` calling an `input`): [purity-not-enforced](../../issues/purity-not-enforced.md).
- Example programs: [example-programs-docs-examples](../../issues/example-programs-docs-examples.md).
- A way for users to send feedback: the `user-feedback-phase-*` issues in
  the root [issues/](../../../issues/).

## Not checked

- macOS: no Mac in the sandbox, so the brew steps were only read.
- `cargo test` and the CI task (no `mise` in the sandbox); CI's stored
  eval results stand in for them.
