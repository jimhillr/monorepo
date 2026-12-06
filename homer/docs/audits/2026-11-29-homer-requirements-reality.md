# homer: requirements against reality

- Actor: homer
- Audit: requirements-reality
- Target: homer

The homer actor's charter is to make homer's house search accurate while
it stays on RapidAPI's free plan. This audit checked each requirement in
[requirements.md](../requirements.md) and each eval in
[evals.toml](../../evals.toml) against the code on `main` (6f0590f,
2026-11-29), by reading every source and test file and running the binary
and the test suite (84 tests, all passing).

## Since last look

This is the homer actor's first report, so there is nothing to compare
with. The next run should check whether the five issues below were worked.

## Scope

- `homer/src/` (`main.rs`, `zillow.rs`, `evaluate.rs`, `report.rs`,
  `quota.rs`), `homer/tests/cli.rs` and every case in `homer/tests/cmd/`.
- `homer/docs/requirements.md`, `evals.toml`, `docs/mission.md`,
  `docs/roadmap.md`, `docs/cost.toml`, `docs/threat.toml`, the user guide
  and the issue files.
- Each eval's `filter` or `glob` against `cargo test -- --list`: every
  filter matches at least one test, and `quota-used-up-transcript`'s
  missing `glob` falls back to `tests/cmd/HOME-004-*.toml`, which exists.
- The `rapidapi-free-plan` setting in `standards/settings.toml` (present,
  every 30 days).
- Python: none found in homer (no `.py`, `requirements.txt` or
  `pyproject.toml`).

## Findings

1. **Price doesn't say what kind of price it is** (charter: accuracy).
   `parse_property_details` takes `price`, else `zestimate`, and never
   reads `homeStatus`. In Zillow's property schema `price` is the asking
   price when for sale, the last sale price when sold or off market, and
   the monthly rent when for rent. So a rental passes any `--max-price`,
   and an estimate reads like an asking price. Not checked against a live
   response (no key here, by rule). Fixed: homer now reads `homeStatus` and
   labels the price (`price_kind`, HOME-001).
2. **Evals only test homer's own idea of the API.** Every mock body is
   hand-written from the same field names the parser uses, so a change in
   the zillow-com1 response would leave every eval green and every lookup
   empty. This is the "eval passes without checking real content" case.
   Issue:
   [contract-fixture-from-documented-response](../../issues/contract-fixture-from-documented-response.md).
3. **Bathrooms are rounded in the text report.** `{:.1}` prints 1.75 as
   `1.8` and 2.75 as `2.8` (checked with rustc), against HOME-001's "never
   a wrong or truncated number", and can print
   `Bathrooms: 1.8 (need at least 1.8)` for a miss. Issue:
   [bathrooms-shown-without-rounding](../../issues/bathrooms-shown-without-rounding.md).
4. **Shipped behaviour with no requirement or named eval.** `not-found`
   (a 200 reply with no property stops homer) has no requirement;
   `not-found`, `fuzzy-match` and `contradictory-bedrooms` have transcript
   cases but no eval names them, and `cli-transcripts`, which runs every
   case, is filed under HOME-005 only. Issue:
   [evals-name-every-transcript](../../issues/evals-name-every-transcript.md).
5. **A lost reply isn't counted against the quota.** `record_quota` runs
   only after `send()` succeeds, so a request that reached RapidAPI but
   timed out is never counted, unlike HOME-004's "counts a request with no
   quota headers as one used". There is no explicit client timeout either.
   Issue:
   [count-request-when-reply-is-lost](../../issues/count-request-when-reply-is-lost.md).

## Smaller notes

- `requirements.md` still frames homer as "a CLI run by hand on Jim's
  machine" scored against "Jim's preferences", while the mission and the
  user guide say it is for anyone house hunting. Worth a wording pass when
  the web UI's first requirement is written.
- The mission says lookups use "their own free RapidAPI key, never ours",
  and `docs/cost.toml` (reviewed 2026-11-26) says "the user supplies the
  key". Jim chose one shared key on 2026-11-29; the branch that accepts
  decision 0001 should update both, and the next cost-drift audit should
  check it did.
- `docs/roadmap.md` lists "showing the address Zillow matched (#921)" as an
  open PR; it is in the code now.
- `issues/table-driven-evaluate-property.md` points at `src/main.rs`; the
  code it describes is in `src/evaluate.rs` since the module split.
- `threat.toml`'s HOMER-T1 says the key "is never written to a file", but
  the user guide suggests adding `export RAPIDAPI_KEY=...` to `~/.bashrc`
  and passing `--api-key` (shell history). For the risk actor.
- `Type:` prints Zillow's raw enum (`SINGLE_FAMILY`); a friendlier label
  would help the web UI's users.
- The contradictory-preferences check covers only bedrooms. Nothing else
  can contradict today (there is no `--min-price` or `--max-sqft`), so this
  is fine until a criterion gains a second bound.

## Already tracked

- Table-driven scoring:
  [table-driven-evaluate-property](../../issues/table-driven-evaluate-property.md).
- The trycmd stage for `cd` evals:
  [eval-engine-phase-2-trycmd-script](../../../issues/eval-engine-phase-2-trycmd-script.md).
- Web UI phases 1 to 5 (`web-ui-*` issues).

## Not checked

- The live zillow-com1 API: no workflow or agent may use the RapidAPI key
  (FT-002), so field meanings come from Zillow's documented schema.
- The RapidAPI subscription and billing (the `rapidapi-free-plan` setting is
  Jim's check).
- The web UI, which isn't built yet.
