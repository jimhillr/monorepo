# Contributing to infra/spikes/product_mail

## Getting Started

Install the toolchain with mise (see the root [AGENTS.md](../../../AGENTS.md)
"Dev commands"), then:

```bash
cd infra/spikes/product_mail
mise install
mise run ci
```

The logic in `src/lib.rs` runs natively with `cargo test`; the workers-rs
glue (`src/glue.rs`) compiles under `--target wasm32-unknown-unknown`.

## Trying a message locally

```bash
wrangler dev --port 8799
curl -X POST "localhost:8799/cdn-cgi/handler/email?from=ana@example.com&to=privacy@blue-eel.jimhillr.com" \
  --data-binary @message.eml
```

`message.eml` is a raw message with CRLF line ends and a `Message-ID`.
Wrangler prints where it wrote the answer.
