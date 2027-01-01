# Controlled Chaos requirements-reality audit, 2026-12-05

- Actor: controlled_chaos
- Audit: requirements-reality
- Target: controlled_chaos

Charter: make Controlled Chaos fun and playable on phones and desktops.
Rules read: [product-lifecycle.md](../../../standards/docs/product-lifecycle.md),
[web.md](../../../standards/docs/web.md), [evals.md](../../../standards/docs/evals.md).

## Since last look

This actor's last report was the
[live-ux audit of 2026-11-29](2026-11-29-controlled_chaos-live-ux.md).
Its three issues ([show-battle-result](../../issues/show-battle-result.md),
[every-turn-keeps-a-choice](../../issues/every-turn-keeps-a-choice.md),
[draw-category-colors-on-cards](../../issues/draw-category-colors-on-cards.md))
are all still open, so the game plays the same as then. The requirements
and evals are in better shape than most products': every `cargo` eval
filter matches at least one real test, and the 2026-12-05 07:12 UTC CI run
on the `evals-results` branch passed every `ci` and `cd` eval.

## Scope

- Every requirement in [requirements.md](../requirements.md) (CHAOS-001 to
  CHAOS-009) and every eval in [evals.toml](../../evals.toml).
- Each `cargo` filter grepped against `src/` and `smoke/` (all 40 match).
- `src/rules.rs`, `src/telemetry.rs`, `src/settings.rs`, `src/theme.rs`,
  `src/card_library.rs`, `src/game.rs` set-up, `web/_headers`,
  [official_rules.md](../official_rules.md) and the
  [user guide](../user/README.md) against the accept lines.
- The eval results in `results/controlled_chaos/2026-11.jsonl` and
  `2026-12.jsonl` on the `evals-results` branch.
- The `controlled_chaos-nightly` release and the `nightly-downloads.yml`
  runs, through the GitHub API (read-only).

## Findings

1. **The "own scripts only" CSP eval can't fail on an extra host**
   (CHAOS-009). The eval is a substring match on
   `script-src 'self' 'wasm-unsafe-eval'`, and the live header already
   carries `https://static.cloudflareinsights.com` after it. The
   requirement and the header disagree, and the eval can't tell.
   `csp-eval-checks-whole-script-src`, since closed by the `web_headers_` tests and the whole-directive eval.
2. **The production panic eval has never run, and its metric doesn't
   exist** (CHAOS-001). `no-panics-in-production` names
   `controlled_chaos_error_events`, which appears nowhere but
   `evals.toml`; the telemetry Worker writes to one dataset, `telemetry`.
   No `observe` result has ever been stored.
   [panic-metric-has-a-query](../../issues/panic-metric-has-a-query.md)
3. **CHAOS-006 promises more than its evals check, and the game sends an
   unlisted `quit` event.** Round events have a test but no eval;
   "desktop and Android send nothing" has no check at all; DNT and GPC are
   the Worker's (TELE-003) job.
   [telemetry-evals-cover-every-promise](../../issues/telemetry-evals-cover-every-promise.md)
4. **"Starts accessible when the browser asks for more contrast"
   (CHAOS-004) is untested** because the media query is read only on wasm.
   [prefers-contrast-starts-accessible-eval](../../issues/prefers-contrast-starts-accessible-eval.md)
5. **The nightly downloads' freshness (CHAOS-008) is unchecked.** The
   evals check that the assets exist, not that they are from last night.
   Both were from 2026-12-04 19:49 UTC at the time of the audit.
   `nightly-downloads-are-fresh`, since closed by the eval of the same name.
6. **Settings on web and Android (CHAOS-005) are untested.** Only the
   desktop file store has tests; localStorage and Android's data folder
   are compiled only for their targets.
   [settings-store-web-and-android-tested](../../issues/settings-store-web-and-android-tested.md)

## Smaller notes

- CHAOS-002's immediate losses can't happen in a real game today: each
  player has 20 life, the 18-card deck allows at most 12 battles, and no
  card changes civilians. The evals test the engine's branches, which is
  right, and the user guide already says every game ends with the deck.
  The accept line could say so too until the full deck lands.
- The header of `requirements.md` still says "Controlled Chaos has no deep
  review yet" and that only CHAOS-001 is a `must`; worth a re-read when
  Jim next reviews the requirements.
- CHAOS-001's accept line names `jimhillr-controlled-chaos.pages.dev`; it
  moves with the subdomain work below.

## Already tracked

- Immediate losses unreachable: [rules-full-action-deck](../../issues/rules-full-action-deck.md)
  and [rules-civilian-cards](../../issues/rules-civilian-cards.md).
- Metric evals not collected at all: [evals/issues/metric-eval-kind.md](../../../evals/issues/metric-eval-kind.md).
- Playing full rounds against the live build (CHAOS-001's accept line):
  [deploy/issues/bevy-uat-smoke-in-ci.md](../../../deploy/issues/bevy-uat-smoke-in-ci.md).
- Category colors on screen (CHAOS-004):
  [draw-category-colors-on-cards](../../issues/draw-category-colors-on-cards.md).
- Moving to `<name>.jimhillr.com`:
  [jimhillr-com-phase-4-move-to-subdomain](../../issues/jimhillr-com-phase-4-move-to-subdomain.md).
- The Web Analytics beacon:
  [telemetry/issues/web-analytics-beacon-snippet.md](../../../telemetry/issues/web-analytics-beacon-snippet.md).

## Not checked

- The live site and the telemetry Worker: the audit sandbox's network
  policy blocks `*.pages.dev` and `*.workers.dev`. The CI `cd` results of
  2026-12-05 stand in for them.
- The tests were not run (no `mise` in the sandbox); their pass state is
  from CI's stored results.
