---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

The observe eval `no-panics-in-production` (CHAOS-001) names the metric `controlled_chaos_error_events` from `analytics-engine`, but nothing defines it: the telemetry Worker writes every event to the one Analytics Engine dataset `telemetry` (`telemetry/wrangler.toml`), and the name appears only in `evals.toml`. The eval has never produced a result (no `observe` rows in `results/controlled_chaos/` on the `evals-results` branch), so a panic in production is invisible to the evals. When [metric-eval-kind](../../evals/issues/metric-eval-kind.md) lands, define this metric as a query (kind `error`, project `controlled_chaos`, last 7 days) where that work keeps metric definitions, and check the eval reports. See the [audit report](../docs/audits/2026-12-05-controlled_chaos-requirements-reality.md).
