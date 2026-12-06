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

A new kind of scheduled process (a GitLab pipeline schedule, another
agent vendor, a self-hosted cron) adds its reader to `chores schedules`
in the same PR that adds the first one, so it shows up in the inventory.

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
  ---
  ```

  Then the body: what it does, why (with Jim's words), its history, and
  the exact prompt in a `text` block.
- **SCH-002:** the docs match what the vendor runs. Export the vendor's
  scheduled tasks (for Claude, the JSON of a `list_triggers` call with
  `recurring: true`) and run `chores schedules --live <file>`. It fails
  when an enabled task has no doc naming its trigger (a hidden cron), a
  `live` doc's task is disabled or gone, an enabled task's doc says
  `off`, or the schedule or time zone differ. Disabled tasks with no doc
  are ignored. The vendor's list isn't reachable from CI, so an agent
  runs this whenever it creates, changes or deletes a scheduled task,
  and fixes the doc in the same PR.
- Whoever creates, changes or deletes an agent scheduled task updates its
  doc here in the same PR (or the next one, when the change came first).
  A task that starts fresh runs can't be edited in place: delete and
  recreate it, then update `trigger`.
