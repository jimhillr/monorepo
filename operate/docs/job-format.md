# Job Engine File Format

Every deterministic scheduled job is declared in `<project>/jobs/<name>.toml` ([decision 0003](decisions/0003-job-engine.md)) and validated by `chores schedules` (`SCH-005`).

```toml
name = "delete-branches"
schedule = "0 9 * * *"
timezone = "UTC"
command = "github-delete-branches"
timeout_seconds = 120
credentials = ["github:contents:write"]
record = "evals-results:jobs/delete-branches.json"
notify = "operate/watchdog"
state = "live"
description = "Delete merged non-protected branches on GitHub."
```

## Fields (`SCH-005`)

| Field | Required | Meaning |
| --- | --- | --- |
| `name` | yes | Kebab-case job name; must match the `<name>.toml` file stem. |
| `schedule` | yes | Standard 5-field cron expression (`min hour dom month dow`). |
| `timezone` | yes | IANA time zone (e.g. `UTC`, `America/Los_Angeles`). |
| `command` | yes | Deterministic handler or command name executed by the job engine. |
| `timeout_seconds` | yes | Positive integer run timeout in seconds. |
| `credentials` | no | List of secrets credential names (never secret values or `=` assignments). |
| `record` | yes | Where the JSON run record is written (`<branch>:<path>`). |
| `notify` | yes | Alert destination on status change, failure, or missed run. |
| `state` | no | `live` (default) or `off`. |
| `description` | no | One-line human summary. |
