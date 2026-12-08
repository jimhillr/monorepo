# Post-quantum Rust dependencies

How our Rust builds get post-quantum key exchange, the minimum versions
we hold them to, and the check that finds the gaps. It puts the Rust
Foundation's recommendations of 2026-12-04
([athenaeum note](../../athenaeum/resources/security/rust-post-quantum-cryptography.md))
into practice under
[risk decision 0002](decisions/0002-post-quantum-cryptography.md) and
rule 6 of [security.md](../../standards/docs/security.md#rules).

## Why it matters to our users

TLS recorded today under classical key exchange can be decrypted once a
large quantum computer exists ("harvest now, decrypt later"). Our Rust
services and tools carry sign-in tokens, family recipes, backups and
forge credentials over TLS. Most of the Rust ecosystem already supports
the hybrid X25519MLKEM768 group, but only with the right crate versions,
crypto provider and features, so a build can silently go without it.

## The rules

Each applies to native builds. WebAssembly builds (Workers, Dioxus web)
use the host's TLS, Cloudflare's or the browser's, and are exempt; a
lockfile can't tell the two apart, so the check may still list a crate
that only a wasm build uses, and the fix is then a recorded exception.

| Code | Rule | Why |
| --- | --- | --- |
| PQC-101 | `rustls` 0.23.48 or later | From 0.23.48 rustls always prefers post-quantum key exchange, prefers the safer elliptic curves when the peer has none, and deprecates `ring`. Before it, PQ needed the default-on `prefer-post-quantum` feature, which `default-features = false` silently dropped. |
| PQC-102 | `rustls` uses the `aws-lc-rs` provider (its default), never `ring` | `ring` has no post-quantum algorithms. `rustls-graviola` is the other provider the Foundation names; third-party providers are not maintained by the rustls team, so use one only with a decision. |
| PQC-103 | No other crate depends on `ring` | Same reason. Known fixes: `quinn`/`quinn-proto` with the `rustls-aws-lc-rs` feature, `rcgen` with `aws_lc_rs` (`aws_lc_rs_unstable` for ML-DSA), `reqwest` 0.13 on its default rustls backend, `ureq` 3.6.0. |
| PQC-104 | `ureq` 3.6.0 or later | 3.6.0 moves ureq's default backend from `ring` to `aws-lc-rs` and uses rustls 0.23.48. The Foundation prefers the upgrade to turning on `aws-lc-rs` in an older ureq. |
| PQC-105 | `openssl-sys` 0.9.110 or later, built against OpenSSL 3.5 or later | OpenSSL has post-quantum key exchange from 3.5. A statically linked binary can be checked with `strings <binary> \| grep -m1 -E '^OpenSSL [0-9]+\.[0-9]+'`. |
| PQC-106 | Avoid `native-tls` | Its post-quantum support depends on the system: OpenSSL 3.5+ on Linux, and none on macOS, whose Secure Transport API is deprecated and has no PQC. We standardize on rustls instead. |

`reqwest` supports PQC from 0.12 with `native-tls` and from 0.13 with
either backend (rustls, now its default, or `native-tls`); on our rules
that means reqwest 0.13 on rustls with `aws-lc-rs`.

For lower-level needs (our own ML-KEM or ML-DSA), RustCrypto's `ml-kem`,
`ml-dsa` and `slh-dsa` crates exist; adopting one is a risk decision,
because decision 0002 hasn't approved them for production yet.

## The check

`chores pqc-deps` reads every tracked `Cargo.lock` and reports PQC-101
to PQC-106 ([chores README](../../chores/README.md)). It runs in
`mise run //:audit`, so in the git hooks and PR CI, as warnings until
[rustls-off-ring](issues/rustls-off-ring.md) is done; after that it
becomes `--strict`. It replaces the Foundation's `cargo tree | grep`
one-liners, which need every crate downloaded and someone to run them:
a lockfile already names each package's version and the dependencies
the build enabled. The static OpenSSL check is not automated because we
build no binary that links OpenSSL statically; add it if one appears.

`cargo-deny` already watches RustSec advisories, including maintenance
and yanked-crate advisories, on every lockfile a change touches and
nightly on all of them (SEC-003 in
[security.md](../../standards/docs/security.md#checks)), which is the
Foundation's other recommendation.

## Toolchain and registry

From the same post, for our own builds rather than our users' traffic:

- `cargo` from rustup on Linux and macOS defaults to post-quantum TLS
  since Rust 1.89 (August 2025). On Windows no version does without
  manual configuration (rust-lang/cargo#17857); we don't build on
  Windows today.
- `rustup` supports PQC since 1.28.0, but up to 1.29.3 doesn't prefer it
  over classical groups. 1.29.4 is planned to prefer it; pick it up in
  CI and sandboxes once released.
- crates.io, index.crates.io and static.crates.io serve post-quantum TLS
  and prefer it when the client offers it. Trusted Publishing tokens
  from GitHub are not post-quantum yet; we publish no crates, so it
  doesn't touch us.

## Where the work is

- [rustls-off-ring](issues/rustls-off-ring.md): bring every lockfile to
  zero `pqc-deps` findings.
- The [SBOM and cryptography inventory plan](plans/2026-12-sbom-and-crypto-inventory.md):
  the wider inventory and ratchet (PQC-001 to PQC-004), of which these
  checks are the dependency part.
