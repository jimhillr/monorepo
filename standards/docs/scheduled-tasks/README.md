# Scheduled processes

Jim, 2026-12-01: no hidden crons. Every scheduled process is visible to
Jim and documented in the repo, whichever vendor runs it. This folder
holds the agent scheduled tasks, the one kind whose schedule lives
outside the repo; the rest are defined in the repo already.

## The inventory

Never keep a hand-written list of schedules. The inventory is generated
from the files that define each process:

```bash
cargo run --quiet --manifest-path chores/Cargo.toml -- schedules
```

| Kind | Defined in |
| --- | --- |
| `agent:<runner>` | one doc per task in this folder, with front matter |
| `github-actions` | the `schedule:` `cron:` lines of `.github/workflows/*.yml` |
| `cloudflare-cron` | `[triggers] crons` in each Worker's `wrangler.toml` |
| `cloudflare-alarm` | `[[alarm]]` entries in the `alarms.toml` beside a Worker's `wrangler.toml`, one per Durable Object that sets alarms (an alarm is set in code, so its schedule is written in words) |
| `dependabot` | each `updates` entry's `schedule` in `.github/dependabot.yml`, one row per ecosystem and schedule |

A new kind of scheduled process (a GitLab pipeline schedule, another
agent vendor, a self-hosted cron) adds its reader to `chores schedules`
in the same PR that adds the first one, so it shows up in the inventory.
`chores schedules --check` fails (SCH-004) on a file that defines a
schedule it can't read yet: a Worker cron in `wrangler.json` or
`wrangler.jsonc`, a GitLab CI job for a pipeline schedule, or a Worker whose
code sets Durable Object alarms (`set_alarm`, `setAlarm`) with no
`alarms.toml` beside its `wrangler.toml`.

Deterministic scheduled work (a check, sync, report or rebuild) does not
belong here or in a forge's scheduler: it runs on the job engine
([operate decision 0003](../../../operate/docs/decisions/0003-job-engine.md)).
Agent scheduled tasks are for judgement work only.

## Rules

- **SCH-001:** every doc here starts with front matter, checked by
  `chores schedules --check` in `mise run //:audit`:

  ```yaml
  ---
  name: Credit window check      # the task's name at the vendor
  runner: claude                 # the agent vendor that runs it
  schedule: "53 * * * *"         # five-field cron
  timezone: UTC                  # or an IANA zone such as America/New_York
  state: live                    # live (enabled) or off (disabled or not created)
  trigger: trig_01...            # the vendor's id; required when live
  pauses_itself: true            # optional: the task may switch itself off while live
  ---
  ```

  Then the body: what it does, why (with Jim's words), its history, and
  the exact prompt in a `text` block.
- **SCH-002:** the docs match what the vendor runs. Export the vendor's
  scheduled tasks (for Claude, the JSON of a `list_triggers` call with
  `recurring: true`) and run `chores schedules --live <file>`. It fails
  when an enabled task has no doc naming its trigger (a hidden cron), a
  `live` doc's task is disabled or gone, an enabled task's doc says
  `off`, or the schedule or time zone differ. A doc with `pauses_itself: true` may be
  disabled while it says `live`, for a task that switches itself off. Disabled tasks with no doc
  are ignored. The vendor's list isn't reachable from CI, so an agent
  runs this whenever it creates, changes or deletes a scheduled task,
  and fixes the doc in the same PR.
- Whoever creates, changes or deletes an agent scheduled task updates its
  doc here in the same PR (or the next one, when the change came first).
  A task that starts fresh runs can't be edited in place: delete and
  recreate it, then update `trigger`.
- **SCH-003:** the Worker crons match what Cloudflare runs. Export each
  Worker's crons (`GET /accounts/{account}/workers/scripts` for the
  names, then `.../workers/scripts/{name}/schedules` for each) as a JSON
  array of `{"id": "<script name>", "crons": ["..."]}` and run
  `chores schedules --live-workers <file>`. It fails on a cron that runs
  with no `wrangler.toml` defining it (a hidden cron), and shows a
  defined cron that doesn't run, such as a Worker not deployed yet, as
  `off`. An agent runs it with SCH-002 whenever it changes a Worker's
  crons by hand, and when it audits the schedules.
- **SCH-004:** no file defines a schedule `chores schedules` can't read
  (see "The inventory" above). Add the reader in the same PR.
