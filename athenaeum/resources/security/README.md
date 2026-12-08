# Security references

Articles, guides and saved copies we lean on when we build sign-in,
secrets and cryptography. The rules live in
[standards/docs/security.md](../../../standards/docs/security.md) and the
risk domain's decisions; these notes explain where the rules come from.
When a rule and a note disagree, the rule wins.

## Sources

- [Rust, Post-Quantum Cryptography, and You](rust-post-quantum-cryptography.md)
  (Rust Foundation, 2026-12-04): which Rust TLS crates and versions give
  post-quantum key exchange, and how to check yours. Backs
  [risk decision 0002](../../../risk/docs/decisions/0002-post-quantum-cryptography.md).
- [CIAM and JWT notes](ciam.md): OAuth 2.0 for a Rust CLI and JWTs in
  cookies with Axum.

New notes follow the shape in
[code_quality/README.md](../code_quality/README.md#adding-a-source):
owner, original link, licence, what we take, what we leave, where it shows
up.
