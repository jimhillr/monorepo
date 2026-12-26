# Quality actor: pattern drift in error types

- Actor: quality
- Audit: pattern-drift
- Target: all
- Concern: how every Rust crate defines, carries and reports errors
  (QUAL-207, QUAL-303).
- Date: 2026-11-29

## Since last look

This is the quality actor's first run, so there is nothing to compare
with. Next time, look again at the counts in the tables below. The
ratchet doesn't count these findings yet, because no project has a
`docs/quality.toml` (code quality phase 1, already tracked).

## Scope

- Every tracked `Cargo.toml` with a `[package]`, except on-hold projects
  (luggage, starcraft, profiles), athenaeum exercises and the royalty test
  fixtures: 29 library crates and 23 binaries (four crates are both).
- In each crate's `src/`: `Result<_, String>`, `Box<dyn Error>`,
  hand-written and `thiserror` error types and their `Display` messages,
  `std::error::Error` impls and `source()`, `map_err(|e| e.to_string())`
  and `format!` contexts, `anyhow` and `.context()`, and errors thrown
  away with `.ok()`, `let _ =` and `unwrap_or_else(|_| ...)`.
- How each binary's `main` reports a failure.
- The rules: QUAL-207, QUAL-303 and QUAL-305 in
  [code-quality.md](../code-quality.md), "Proper Error Handling" in
  [rust.md](../rust.md), the anyhow and thiserror rows of the
  [tech radar](../tech-radar.md), and the athenaeum notes
  ([effective-rust.md](../../../athenaeum/resources/code_quality/effective-rust.md)
  item 4, [rust-api-guidelines.md](../../../athenaeum/resources/code_quality/rust-api-guidelines.md)
  C-GOOD-ERR, [resources/rust](../../../athenaeum/resources/rust/README.md)).

## The ways the repo does it today

| Shape | Where | Count |
| --- | --- | --- |
| Library with a `thiserror` enum | auth_sdk, evals/model, cahokia/ui | 3 |
| Library with a hand-written enum (`Display` + `impl Error`) | cookbook/core, cahokia/core, pane/model, bear_down/core (`ParseError`), controlled_chaos, my_lang | 6 |
| Library returning `Result<_, String>` from a `pub fn` | bear_down/core, cost/model, design_system/model, pane/model, telemetry, threat/model, secrets/service | 7 |
| Binary on `anyhow` with `.context()`, `main` printing `<name>: {e:#}` | chores, cost/cli, evals/cli, royalty/cli, threat/cli, homer, infra | 7 |
| Binary on `Result<_, String>` that rebuilds context with `format!` | pane/snapshot, bear_down/cli, design_system/cli, design_system/preview | 4 |
| Binary on `Box<dyn Error>` and `process::exit` | cookbook/recipe_gen | 1 |
| Worker: `worker::Result` in the glue, a core error mapped to a status | tofu_state, secrets/service, forge/merger | 3 |

Some library crates (the `cloudflare` stubs, palette, royalty/model) have
no fallible public API and aren't counted.

## The pattern

QUAL-207 already names it, and the tech radar agrees (anyhow "error
handling in applications", thiserror "error types in libraries"). The
repo's best examples are the pattern to follow:

1. **Library:** a `thiserror` enum per public boundary, with lowercase
   messages and no trailing punctuation, ids and paths as fields instead
   of pre-written sentences, and the cause kept as `#[source]` or
   `#[from]`. A `pub fn` never returns `Result<_, String>`. Exemplars:
   `evals_model::ParseError`, and `pane_model::SnapshotError` for a
   hand-written enum done right.
2. **Binary:** `anyhow::Result` with `.context()` saying what was being
   done, and `fn main() -> ExitCode` printing `<name>: {e:#}`. Exemplars:
   `chores`, `cost`, `threat`.
3. **Worker:** `worker::Result` only in the glue. The pure core returns
   its typed error, the glue maps it to a status and logs its cause.
   Exemplar: `forge/merger`. `tofu_state` loses the cause (finding 5).

Why: callers can match a typed enum but not a string (Effective Rust item
4). `.context()` gives the same "path: cause" messages that the
hand-rolled `format!` calls write, in a quarter of the code, and
`{e:#}` prints the whole chain. Keeping the source keeps the cause for
logs. The tech radar already adopts both crates at $0, so the pattern
adds no new technology.

## Findings

1. **The standard shows the wrong pattern.** The "Proper Error Handling"
   example in `rust.md` uses `anyhow::anyhow!` for every crate, which
   contradicts QUAL-207 for libraries. The "error type design" note that
   the code_quality README points to is only a bare link. Only 3 of 29
   library crates use `thiserror`.
   [standards/issues/error-pattern-in-rust-md.md](../../issues/error-pattern-in-rust-md.md)
2. **Cookbook readers see a stuttering error.** A missing day shows
   "Could not load recipe for day 5: Recipe not found: Recipe with id
   'day-5' not found". `RecipeError::NotFound`'s `Display` adds a prefix
   to a sentence that `data_md` already wrote in full
   (`data_md/src/embedded.rs:112`, `web/src/components/recipe.rs:96`).
   `RecipeError` and `PlanError` are identical twins with capitalised
   messages, and their I/O causes are flattened to `String`.
   [cookbook/issues/recipe-error-messages.md](../../../cookbook/issues/recipe-error-messages.md)
3. **auth_sdk's `ParseError` says nothing.** Eleven call sites map URL
   parse failures with `map_err(|_| AuthError::ParseError)`, so a bad
   issuer or redirect URL shows only "parse error".
   `AuthError::Unknown` is never constructed outside tests, and most
   variants repeat `Error` in their names.
   [auth_sdk/issues/auth-error-says-what-failed.md](../../../auth_sdk/issues/auth-error-says-what-failed.md)
4. **bear_down's core API returns strings.** `Standings::from_season`,
   `from_games` and `Schedule::as_of` return `Result<_, String>`, next to
   a good `games::ParseError`. The CLI hand-rolls 8 `format!` contexts.
   [bear_down/issues/typed-errors-in-core.md](../../../bear_down/issues/typed-errors-in-core.md)
5. **tofu_state drops the cause of a store failure.** Its doc says the
   `StoreError` message is "for the Worker's own log", but `handle` throws
   it away with `unwrap_or_else(|_| ...)` (`backend.rs:115`), and the glue
   logs only the method and path (`lib.rs:156`). `StoreError` has no
   `Display` or `Error` impl.
   [tofu_state/issues/log-store-error-cause.md](../../../tofu_state/issues/log-store-error-cause.md)
6. **my_lang's errors don't chain.** `CodegenError` doesn't implement
   `Error`. `AotError`, `JitError` and `CliError` hold causes but have no
   `source()`, and they store `ParseError` as a `{e:?}` string
   (`aot.rs:145`, `jit.rs:108`).
   [my_lang/issues/error-traits-and-sources.md](../../../my_lang/issues/error-traits-and-sources.md)
7. **controlled_chaos's `RulesError` isn't an `Error`.** It has `Display`
   only, unlike the two error types next to it.
   [controlled_chaos/issues/rules-error-is-an-error.md](../../../controlled_chaos/issues/rules-error-is-an-error.md)
8. **cahokia's `FamilyTreeError` messages are capitalised**, and
   `InvalidRelationship` carries a sentence instead of the ids.
   [cahokia/core/issues/family-tree-error-messages.md](../../../cahokia/core/issues/family-tree-error-messages.md)
9. **design_system hand-rolls errors in all three crates.** The model has
   5 public `Result<_, String>` functions, and the CLI and preview have 12
   `map_err` contexts.
   [design_system/issues/typed-errors.md](../../../design_system/issues/typed-errors.md)
10. **pane/snapshot is the largest hand-rolled error path**: 22
    `Result<_, String>` functions and 22 `map_err(|e| format!(...))`
    calls. `pane_model`'s parsers return strings too, and three
    `parse.rs` helpers turn a TOML error into `None` without saying why.
    [pane/issues/typed-errors.md](../../../pane/issues/typed-errors.md)

## Smaller notes

- `cost/model` (6 public `parse_*` functions), `threat/model`
  (`parse_threat_file`, `parse_setting_ids`) and `telemetry`
  (`event::parse`) return `Result<_, String>` from `pub fn`s. Fix them
  when someone next touches these crates (QUAL-503). Callers today only
  print the string. `telemetry`'s strings become HTTP 400 bodies, so
  there a string is close to the right shape.
- `secrets/service` uses `Result<_, String>` inside the Worker glue, with
  messages that hold no key material. That fits the Worker shape. Leave it.
- `evals/cli/src/http.rs` uses `Result<Response, String>` for a fetch
  trait inside an `anyhow` binary. It's a test seam whose failure message
  becomes the eval's note, so it's acceptable.
- `let _ = writeln!(string, ...)` appears about 40 times in chores, cost
  and controlled_chaos. Writing to a `String` can't fail, so this is fine,
  but the repo has no single idiom for it. Consider a shared
  `push_line`-style helper or `#[expect]` with a reason if pedantic ever
  flags it.
- These best-effort browser and storage writes are ignored with
  `let _ =` and no comment saying why that's safe: `design_system/dioxus`
  (`set_item`, `set_attribute`), `bear_down/web` (`set_item`) and
  `auth_sdk/src/web.rs:163` (`remove_item` of the app state at sign-in).
  Each needs a one-line reason (QUAL-207).
- `cost/cli` turns parse failures into "empty" on purpose, with a
  comment that says why (`summary.rs:69`, `check.rs:111`). This is the
  model for an error that is deliberately ignored.
- `cookbook/recipe_gen` reads a hard-coded `../content` path and has to
  be run from its own folder.

## Already tracked

- my_lang parse errors print debug output:
  [my_lang/issues/readable-parse-errors.md](../../../my_lang/issues/readable-parse-errors.md).
- `WebAuthProvider`'s `todo!()` panics (QUAL-208):
  [auth_sdk/issues/web-provider-todo-panics.md](../../../auth_sdk/issues/web-provider-todo-panics.md).
- Ratchet baselines (`docs/quality.toml`) and pedantic in CI:
  [standards/issues/code-quality-phase-1-baselines-and-ci.md](../../issues/code-quality-phase-1-baselines-and-ci.md).

## Not checked

- Clippy pedantic wasn't run. Lint names such as `enum_variant_names` come
  from reading the code, not from clippy output. The phase 1 baselines
  will count them.
- TypeScript error handling in `package.json` projects.
- On-hold projects (luggage, starcraft, profiles).
- Whether error messages match the wording in each project's user guide.
  That belongs to a `user-docs` audit.
