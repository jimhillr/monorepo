# operate/events

The event hub ([decision 0004](../docs/decisions/0004-event-hub.md)). A
service that sees something happen tells the hub; the hub tells everyone
who asked. The sender doesn't know who listens.

- **Private.** The Worker `jhr-sv-p1-ngsw2kqz` has no public address. Only
  a Worker with a service binding to it can call it.
- **One ordered log.** A Durable Object keeps every event for 7 days.
- **Signed.** Each delivery follows [Standard Webhooks](https://www.standardwebhooks.com),
  with a secret of its own for each subscription.

The [merger](../../forge/merger/README.md#telling-the-event-hub) publishes
each change it lands, and the reviews, closes and finished checks it hears of
from GitHub. GitLab's are
[next](../../forge/issues/relay-gitlab-status-from-webhooks.md). Nobody
is sent any yet. The [deploy service](../../deploy/service/README.md) has a
subscription that is off until it is live, and the
[agent inbox](../../genai/issues/agent-inbox-worker.md) comes next.

## Publish

Bind the hub in the sender's `wrangler.toml`:

```toml
[[services]]
binding = "EVENTS"
service = "jhr-sv-p1-ngsw2kqz"
```

Build an `Event` with the [`envelope`](envelope/README.md) crate and call
the Workers RPC method `publish` with its JSON. It answers
`{"seq": 41, "duplicate": false}`. A thrown error means keep the event and
try again; sending one twice is harmless, since the hub drops an ID it
already holds. `{"refused": "..."}` means the event is wrong.

## Subscribe

Add a [subscription file](../docs/subscription-format.md). Then either:

- **Be sent events.** The hub POSTs a JSON array of events, oldest first.
  Check it with `Secret::verify` from the envelope crate, drop a
  `webhook-id` you have seen, answer 2xx within 10 seconds, and do the work
  after answering.
- **Read them.** Call the RPC method `read("<project>/<name>")`. Pass the
  answer's `next` as `after` on the next call to say those events are done
  with. A subscriber that is sent events can read too, to catch up.

## When a delivery fails

| What | What the hub does |
| --- | --- |
| Any answer but 2xx, or none in 10 seconds | Tries again after 10 seconds, 1, 5, 15 and 30 minutes, 1 and 2 hours, then every 4. The same events go under the same `webhook-id`. |
| `Retry-After` in seconds | Waits at least that long, up to 6 hours. |
| A day of failures, or a 410 | Parks the subscription, alerts, and tries every 6 hours. |
| It answers again | Sends everything it missed that is still in the log, and ends the alert. |
| Its events leave the log first | Alerts, and counts what it missed. |

A failing subscriber never holds up another one.

## Is it healthy?

The hub writes `reports/event-hub.json` to operate's R2 bucket
`jhr-os-p1-qkefkb4y` once a day and whenever its alerts change, and logs
each new alert. A bound Worker can call `health()` for the same report, or
fetch `/healthz`. Paging on it is the
[watchdog's](../docs/issues/operate-phase-1-watchdog-worker.md) job, which
isn't built yet.
