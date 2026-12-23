# Subscription file format

A project that wants events from the [event hub](../events/README.md) adds
`<project>/subscriptions/<name>.toml` ([decision 0004](decisions/0004-event-hub.md)).
The hub's build reads every one, so who listens is what the repo says, and
a change to a file deploys the hub. The sender never knows.

```toml
name = "agent-inbox"
description = "Wakes the coordinating agent when an ask to Jim changes."
types = ["forge.change.approved", "forge.change.landed"]
state = "on"

[deliver]
binding = "INBOX"
path = "/events"
secret = "AGENT_INBOX_WEBHOOK_SECRET"

[batch]
wait_seconds = 60
max_events = 50
```

| Field | Required | Meaning |
| --- | --- | --- |
| `name` | yes | Kebab-case, the same as the file's name. The subscription's key is `<project>/<name>`. |
| `description` | yes | Who listens and why, in one line. |
| `types` | yes | The event types it wants. The list is `EventType` in [event.rs](../events/envelope/src/event.rs). |
| `state` | no | `on` (default) or `off`. Off sends nothing and gives up its place in the log. |
| `deliver.binding`, `deliver.path` | one of the two | A Worker of ours: a `[[services]]` binding in [the hub's wrangler.toml](../events/wrangler.toml), and the path to POST to. |
| `deliver.url` | one of the two | Anything else: a public `https://` address with a path. |
| `deliver.secret` | with `deliver` | The name of the Worker secret that signs its deliveries, ending in `_WEBHOOK_SECRET`. Never a value, and never shared. |
| `batch.wait_seconds` | no | Wait this long after the oldest unsent event, so others can go with it. 0 to 600, default 0. |
| `batch.max_events` | no | The most events in one delivery, sent at once when that many wait. 1 to 100, default 50. |

With no `[deliver]` table nothing is pushed: the subscriber calls the
hub's `read` when it runs.

## Adding one

1. Land it with `state = "off"` if the subscriber or its secret isn't
   there yet.
2. Declare the secret in
   [infra/docs/secrets.toml](../../infra/docs/secrets.toml), with both the
   hub and the subscriber as targets. Jim approves the mint.
3. Add `# affected-by: ../../<project>/subscriptions` to
   [the hub's mise.toml](../events/mise.toml), and the `[[services]]`
   binding if it has one.

## Checks

`chores subscriptions` lists every subscription; the audit runs it with
`--check`.

| ID | Fails when |
| --- | --- |
| EVT-001 | A file doesn't read, or isn't in a top-level project's `subscriptions/` folder. |
| EVT-002 | Two subscriptions share a signing secret. |
| EVT-003 | An `on` subscription's `binding` isn't in the hub's `wrangler.toml`. |
| EVT-004 | An `on` subscription's secret isn't declared in `infra/docs/secrets.toml`. |
| EVT-005 | The hub's `mise.toml` has no `# affected-by:` line for the project's folder. |
