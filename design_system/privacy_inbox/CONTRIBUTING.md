# Contributing to design_system/privacy_inbox

## Getting Started

Install the toolchain with mise (see the root [AGENTS.md](../../AGENTS.md)
"Dev commands"), then:

```bash
cd design_system/privacy_inbox
mise install
mise run ci
```

The pure logic (`src/mail.rs`, `src/reply.rs`, `src/store.rs`,
`src/dates.rs`) runs natively with `cargo test`; the workers-rs glue
(`src/glue.rs`, `src/rpc.rs`) compiles under
`--target wasm32-unknown-unknown`.

## Trying a message locally

`wrangler dev` runs the `email` handler against a local D1:

```bash
wrangler d1 migrations apply DB --local
wrangler dev --port 8799
curl -X POST "localhost:8799/cdn-cgi/handler/email?from=ana@example.com&to=privacy@jimhillr.com" \
  --data-binary @message.eml
```

`message.eml` is a raw message with CRLF line ends and a `To:
privacy@jimhillr.com` header. Wrangler prints where it wrote the
automatic answer (`.wrangler/tmp/email/.../reply/*.eml`), and
`wrangler d1 execute DB --local --command "select id, reply from requests"`
shows what was kept.
