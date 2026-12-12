# The Power of 10, in Rust

Gerard Holzmann's ten rules for safety-critical code, written in 2006 at
NASA/JPL's Laboratory for Reliable Software, as they apply to our Rust.
Jim, 2026-12-10: "Lets add adherence to these standards to our quality
standards. Not all are fully aligned in a Rust codebase, but we should
adhere to them and document somehow when we are breaking them."

The rules were written for C, so each one below says what it asks for, what
it means in Rust, how we check it, and where we knowingly depart from it.
They sit beside the QUAL rules in [code-quality.md](code-quality.md) and
reuse them where they already say the same thing. The decision, including
how we extend clippy with our own lints, is
[decision 0042](decisions/0042-power-of-ten.md); the source note is in
[athenaeum](../../athenaeum/resources/code_quality/power-of-ten.md).

## Summary

Each rule is **held** (we follow it as written), **adapted** (we follow its
intent in a Rust form) or a **standing deviation** (we don't follow it, for
a reason given here once, so no per-site record is needed).

| ID | Holzmann's rule | Here | Enforcer (phase) |
| --- | --- | --- | --- |
| P10-1 | Simple control flow: no `goto`, `setjmp`, recursion | Held: no recursion without a stated bound | Review now; our `recursion` lint (3) |
| P10-2 | Every loop has a fixed upper bound | Held | Clippy `infinite_iter`, `maybe_infinite_iter` now; `infinite_loop` (2); our `unbounded_loop` lint (3) |
| P10-3 | No heap allocation after initialization | Standing deviation, adapted: growth from outside input is capped | Clippy `disallowed-methods`, `large_stack_arrays`, `rc_buffer` (2); review |
| P10-4 | Functions fit on a page, about 60 lines | Held | Ratchet `too_many_lines` (QUAL-202) now |
| P10-5 | At least two side-effect-free assertions per function | Adapted: invariants in types first, checked assertions where types can't | Clippy `debug_assert_with_mut_call`, `missing_assert_message` (2); review |
| P10-6 | Data at the smallest possible scope | Held | Compiler; clippy `items_after_statements` now; `shadow_unrelated` (2) |
| P10-7 | Check every return value and every parameter | Held | rustc `unused_must_use` now; clippy `let_underscore_must_use`, `unused_result_ok` (2); QUAL-104 |
| P10-8 | Limit the preprocessor | Adapted to macros and `cfg` | Review now; `chores quality` macro count (4) |
| P10-9 | One level of pointer dereference, no function pointers | Held for raw pointers; standing deviation for closures and trait objects | `unsafe_code = "forbid"` (LIN-002) now; clippy `ref_option_ref`, `type_complexity` |
| P10-10 | All warnings on, warnings are errors, static analysis daily | Held | `-D warnings`, the strict profile (QUAL-401, QUAL-402), CodeQL, cargo-deny, fuzzing |

Phases are those of decision 0042: (2) adds clippy lints to the strict
profile, (3) adds our own lints, (4) lists every exception. "Now" means
today's CI, hooks or ratchet already enforce it.

## The rules

- **P10-1: simple control flow.** Rust has no `goto` or `setjmp`, and
  labeled `break` and `continue` are fine. Recursion is not, unless its
  depth has a bound the code states and checks: a depth argument that
  stops at a limit, or input whose depth was already capped when it was
  parsed. Write the bound in an exception (below). Recursion over data
  from outside (JSON, TOML, schema and policy files) is where an attacker
  can overflow the stack, so a parser either uses an explicit stack (a
  `Vec` work list) or caps nesting. rustc's `unconditional_recursion`
  catches only the infinite case; our `recursion` lint catches direct and
  mutual recursion inside a crate (phase 3).
- **P10-2: every loop has a bound.** A `for` over a collection or a
  bounded range is bounded. A `loop` or `while` needs one you can point
  to: a retry count, a deadline, a page limit, a queue that only shrinks.
  An iterator from `repeat`, `cycle` or an open range (`0..`) needs a
  `take` or a `take_while` that provably ends. Long-running servers are
  driven by the runtime (a Worker handles one request; `tokio` drives a
  task), not by an unbounded loop of ours. A loop that really must run
  forever (a daemon's main loop) returns `!` or records an exception.
- **P10-3: memory (standing deviation, adapted).** Rust code allocates on
  the heap all the time, safely, and forbidding it after start-up would
  rule out Workers, CLIs and web apps. What we keep is the reason behind
  the rule, that memory use stays predictable:
  - every buffer, collection or string filled from outside input has a
    size cap checked before it grows (request bodies, uploads, pages
    fetched, items parsed), and the cap is a named constant;
  - no leaked memory: `Box::leak`, `Vec::leak`, `String::leak` and
    `std::mem::forget` are disallowed outside start-up code (clippy
    `disallowed-methods` and `mem_forget`, phase 2);
  - `Vec::with_capacity` when the size is known, and no large arrays on
    the stack (`large_stack_arrays`).
  Code that runs where memory really is fixed (an embedded target, a
  Worker's 128 MB) says so in its project's docs and follows the rule as
  written.
- **P10-4: short functions.** QUAL-202 already caps function bodies at 60
  lines, Holzmann's own number. Nothing new.
- **P10-5: assertions (adapted).** Holzmann asks for two assertions per
  function on average, to catch states that "should never happen". In
  Rust the first defense is the type system: an invariant a type can hold
  (QUAL-104) is better than an assertion. Where a type can't hold it, check
  it:
  - a precondition on input from outside returns an error (QUAL-207,
    QUAL-208), never a panic;
  - an internal invariant that can only fail through a bug is a
    `debug_assert!` (or `assert!` where it is cheap and a wrong result
    would be worse than a crash), with a message that says what broke
    (`missing_assert_message`, phase 2);
  - an assertion has no side effects (`debug_assert_with_mut_call`, phase
    2), since `debug_assert!` disappears in release builds;
  - `core` and `model` crates (QUAL-102), where the logic lives, are where
    reviewers look for missing invariants first.
  We don't count assertions per function: the count rewards trivial ones.
- **P10-6: smallest scope.** Rust mostly does this already: `let` is
  block scoped and there is no `static mut` without `unsafe`, which we
  forbid. Keep items private unless used (QUAL-105), declare a binding
  where it is first needed, and don't reuse a name for an unrelated value
  (`shadow_unrelated`, phase 2). Global state is a `const`, or a
  `std::sync::OnceLock` set once at start-up.
- **P10-7: check returns and parameters.** `Result` and `#[must_use]`
  values must be used; rustc's `unused_must_use` already fails CI through
  `-D warnings`. Throwing one away on purpose with `let _ =` or `.ok()`
  is caught by `let_underscore_must_use` and `unused_result_ok` (phase 2),
  so a real discard is an `#[expect]` with a reason, which is how the rule
  wants it documented. Parameters are checked by parsing input once at the
  edge into a validated type (QUAL-104), not by checking them in every
  function.
- **P10-8: macros and `cfg` (adapted).** Rust's preprocessor is its
  macros and conditional compilation. Write a function, a generic or a
  trait before a `macro_rules!`; a macro is for what those can't do
  (variadic arguments, generating items, compile-time checks), and its
  doc comment says why. A new procedural macro crate needs a decision
  record. Keep `#[cfg(feature = ...)]` flags few, and test each
  combination CI builds. `chores quality` counts macros and feature flags
  per project in phase 4, so growth is visible.
- **P10-9: pointers (held for raw pointers, standing deviation for the
  rest).** Raw pointers need `unsafe`, which LIN-002 forbids, so the rule
  holds where it matters. References are checked by the borrow checker,
  so more than one level is safe, but `&&T`, `&Option<&T>`
  (`ref_option_ref`) and deep `Rc<RefCell<...>>` chains are a design
  smell for review. Holzmann's ban on function pointers is about static
  analysis of C call graphs; closures and trait objects are core Rust and
  stay allowed. Prefer generics (static dispatch) to `dyn` where both work.
- **P10-10: all warnings, every day.** Held today: `cargo clippy -D
  warnings` (QUAL-401), the pedantic strict profile through the ratchet
  (QUAL-402, QUAL-501), `--all-targets` so tests are linted too, CodeQL
  weekly (decision 0008), cargo-deny and gitleaks in the threat check,
  and fuzzing (decision 0041). The ratchet runs on every push, which is
  more often than Holzmann's daily.

## Recording an exception

Jim asked that we "document somehow when we are breaking them". Every
departure is written down where the code is, so it can't drift from the
code, and lists of them are generated, never hand-kept.

1. **A rule with a lint** (clippy now, ours from phase 3): waive it on the
   one item with QUAL-504's `#[expect]`, and start the reason with the
   rule ID:

   ```rust
   #[expect(clippy::infinite_loop, reason = "P10-2: the daemon's main loop; it exits on SIGTERM")]
   fn serve() { /* ... */ }
   ```

   Our own lints are only known to rustc when dylint runs them, so their
   waivers go behind `cfg_attr`:

   ```rust
   #[cfg_attr(dylint_lib = "jimhillr_lints", expect(recursion, reason = "P10-1: depth capped at 64 by parse_nested"))]
   fn walk(node: &Node, depth: u8) -> Result<(), Error> { /* ... */ }
   ```

2. **A rule with no lint yet** (P10-1 until phase 3, P10-3, P10-5, P10-8):
   a comment on the line above the item, starting with the rule ID, that
   says why it is safe here:

   ```rust
   // P10-1: recursion depth is the schema nesting, capped at 32 by Schema::parse.
   fn resolve(&self, path: &GrantPath) -> Option<&Rule> { /* ... */ }
   ```

   Phase 3 turns these comments into lint waivers as each lint lands.
3. **A standing deviation** (P10-3's heap, P10-9's closures) needs no
   per-site record: this page is the record. A project that departs
   further (say, a crate that must recurse over trees everywhere) waives
   at the crate level with `#![expect(..., reason = "P10-n: ...")]`, and
   the PR says why (QUAL-504).

A waiver without a rule ID in its reason, for a lint this page names,
counts as a finding in phase 4. `chores quality --exceptions` (phase 4)
prints every P10 waiver and comment per project, from the code, for
reviews and the weekly quality triage.
