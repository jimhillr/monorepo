# Contributing to forge/oidc

## Getting Started

```bash
cd forge/oidc
mise install
mise run ci
```

Every rule about a token's claims is in `src/token.rs` and is tested
natively. Keep `src/signature.rs` free of rules: it fetches the issuer's
keys and checks the signature. `deploy/service`'s conformance test runs both
against a real Worker.
