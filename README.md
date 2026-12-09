# feedback-data

Data branch written by `telemetry-feedback-export.yml` through
`standards/scripts/feedback.sh store`: each week's fan votes and A/B
exposures as JSON Lines (`<project>/<season>-week-<nn>.jsonl`), with a
Markdown summary per arm beside each. Free-text notes are omitted from
this public branch (only per-arm note counts are exported); raw notes
stay in Analytics Engine. Never merge it into `main`.
See `bear_down/docs/plans/2026-11-fan-feedback.md` on `main`.
