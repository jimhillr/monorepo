# Gumby roadmap

Gumby is a placeholder (2026-12-08). The [mission](mission.md) is a first
draft, and nothing is built. The work is tracked as issue files in
[`../issues/`](../issues/).

## Product roadmap

### Now

- Interview Jim on Gumby's purpose, users and design
  ([issue](../issues/interview-jim-on-purpose-and-design.md)), and rewrite
  the mission and this roadmap from his answers.
- Settle the name: "Gumby" is a famous toy mark
  ([name check](names/gumby.md)), asked in the same interview.

### Next

- Write `docs/requirements.md` from the interview, with Jim's approval.
- A first slice to build, most likely a session log a beginner can fill in
  at the wall in under a minute, kept on their own device.

### Later

- Progress views, friends and sharing, and anything else the interview
  turns up.

## Technical roadmap

Nothing is chosen yet. When the app is designed, follow the repo's
defaults: a Rust web app on Cloudflare at `gumby.jimhillr.com` (or the name
Jim picks), data in files or on the climber's device before any database
([files before databases](../../AGENTS.md)), and the
[luggage](../../luggage/README.md) idea that a person's data is theirs to
take with them. Estimate its cost now, at 5x and at 100x before the first
deploy ([cost at scale](../../standards/docs/cost.md)).
