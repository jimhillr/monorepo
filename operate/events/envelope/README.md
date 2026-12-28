# operate/events/envelope

What the [event hub](../README.md), its senders and its subscribers share,
so they can't disagree about a field:

- `Event`: the envelope, with [CloudEvents](https://cloudevents.io) 1.0
  field names, and one Rust type for each event type. No field can hold
  text a person typed.
- `Paths`: the files a landing changed. Past 2,400 bytes, or where a name
  holds a character such as a space, it says the folder instead.
- `webhook`: signing and checking a delivery by the
  [Standard Webhooks](https://www.standardwebhooks.com) rules.
- `Subscription`: what a [subscription file](../../docs/subscription-format.md)
  says. The `files` feature adds the parser.

```rust
let event = Event::landed(time, branch, Landed { number, commit, link, seq, changed })?;
hub.publish(event.to_json()?);

// In a subscriber, before reading the body:
Secret::parse(&secret)?.verify(id, timestamp, signature, &body, now)?;
```

Pure Rust with no Workers dependency.
