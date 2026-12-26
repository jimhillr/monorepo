# infra/plan_rules

How to read an OpenTofu plan's JSON (`tofu show -json`), as plain rules with
no I/O. The `infra` CLI uses them on GitHub Actions, and the job runner's
Container ([operate/job_runner](../../operate/job_runner/README.md)) uses the
same ones for the weekly drift check, so the two can't disagree. It is apart
from `infra` so that the Container's image doesn't build the generated
provider bindings.

- `hidden`: a difference that is only a setting the read credential isn't
  shown, or one the vendor writes itself, doesn't count.
- `summary`: what a plan changes or what drifted, in names only, never a
  value.
- `rulesets`: whether a GitHub ruleset was edited after the last apply, which
  a plan can't show.
