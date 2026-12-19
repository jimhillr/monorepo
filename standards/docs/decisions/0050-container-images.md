# 0050: Container images are one static binary on distroless static, built in a separate stage and pinned by digest

- Status: Proposed
- Date: 2026-12-19
- Deciders: Jim
- Asked by: Jim, 2026-12-19 16:08 UTC: "But we likely need standards
  around images. Since most things are going to be just a binary running,
  we should use the smallest possible container base. Maybe find one that
  is hardened and kept tiny. When we design images, use multi step builds
  so that only the resulting required stuff is in the image and not any of
  the build tooling."
- Standard: [containers.md](../containers.md) (IMG rules)
- Related: [security rules 6 to 9](../security.md#rules) (post-quantum,
  zero trust), [licenses](../licenses.md),
  [vendor register](../../../reliability/docs/vendors.md) rows 3 and 17,
  Bear Down's [odds compute plan](https://github.com/jimhillr/monorepo/pull/1727)
  (the first image)

## Context

Until now nothing we ran was a container: Workers and static sites. Jim
chose a Cloudflare Container for Bear Down's odds compute, and the
self-hosted seats in the vendor register (rows 3, 12, 17) are containers
on Flux. So we need one way to make images before the first one lands.

What runs is a Rust binary. It needs a kernel, its own code, CA roots to
make TLS calls, maybe time zone data, and a user that isn't root. A base
image with a shell, a package manager or a libc adds things an attacker
can use and that we have to patch, and gives the binary nothing.

### The bases we compared (2026-12-19)

| Base | Size | What's in it | Hardening and updates | Terms and access |
| --- | --- | --- | --- | --- |
| `scratch` | 0 | Nothing: no CA roots, no `/etc/passwd`, no `/tmp` | Nothing to patch, but we would own the CA bundle and every file we add | No vendor |
| **`gcr.io/distroless/static-debian13:nonroot`** | about 2 MB (6.7 MB on disk) | CA certificates, tzdata, `/etc/passwd` with `nonroot` (65532), `/tmp`; no shell, no package manager, no libc | Built from Debian 13 packages by Google with Bazel, rebuilt on Debian security updates, signed keylessly with cosign; `-debian13` in the name so a Debian move is a reviewed change | Apache-2.0, public, no account; served from Google's registry |
| `cgr.dev/chainguard/static` | about 1 MB | The same idea on Wolfi: CA roots, tzdata, `nonroot` user | Rebuilt daily, signed, SBOM attached; low CVE counts are the product | Free tier only serves `latest` (pinning by digest still works), and Chainguard cut its free catalog in 2023 and again in November 2024, so its terms move; pulls need no account |
| Docker Hardened Images (`dhi.io`) | Varies; Debian or Alpine based | Minimal, non-root, SBOM and SLSA level 3 provenance | Made free and Apache-2.0 in December 2025 | Pulling needs `docker login dhi.io` with a Docker account: a new vendor account and a credential made by hand |
| `alpine`, `debian:*-slim` | 4 to 30 MB | A shell, a package manager, libc | General-purpose, more to patch | Free, public |

We built a trial on 2026-12-19: a static musl binary using `rustls` 0.23
on `aws-lc-rs` and `rustls-native-certs`, compiled in
`rust:1-alpine` and copied onto each base. On distroless static it was
11 MB on disk and 2.1 MB compressed, found 148 CA roots, offered the
ML-KEM hybrid key exchange, ran as uid 65532 and under `--read-only`,
and had no `/bin/sh`. On `scratch` the same binary was 4.5 MB and found
**0** CA roots, so it could make no TLS call without us shipping a bundle.
Pulling `rust:1-alpine` from Docker Hub failed with `429 Too Many
Requests`; the same image through `mirror.gcr.io` worked.

## Decision

1. **The default base is `gcr.io/distroless/static-debian13:nonroot`**
   (IMG-001). It is the smallest base that already holds what a TLS-making
   binary needs, it is hardened by having almost nothing in it, Google
   keeps it patched, and it costs no account and no money. A binary that
   truly needs glibc uses distroless `cc` with a decision in its project;
   language runtimes are not for us (everything is Rust).
2. **Three seats, as for any vendor** (REL-1xx). Seat A is distroless.
   Seat B is `cgr.dev/chainguard/static`, the same shape on Wolfi, used if
   Google's registry is down or distroless stops being kept. The
   self-hosted seat is `scratch` plus a CA bundle and `passwd` line that
   our build stage copies in. All three run the same binary unchanged, so
   switching is one `FROM` line. Docker Hardened Images stay out while
   they need a login (a new account and a hand-made credential).
3. **Multi-stage builds, and nothing from the build ships** (IMG-003). The
   build stage is the official Rust image on Alpine (`rust:1-alpine`),
   which builds static musl binaries with no extra packages, pulled
   through `mirror.gcr.io`. The last stage only copies the binary (and
   any data files the project lists) onto the base.
4. **Every base is pinned by digest** (IMG-002), with the tag kept for
   people. Dependabot's `docker` ecosystem opens the PRs that move a
   digest, so patches arrive reviewed and CI-tested like any dependency.
5. **Non-root, read-only, no secrets in layers** (IMG-005, IMG-006).
6. **Built from `main` only, verified and inventoried** (IMG-007,
   IMG-008): signature check on the base, SBOM and provenance from
   BuildKit, license and CVE checks in `chores containers`.
7. **Small** (IMG-009): over 25 MB compressed needs a reason.

The rules marked "in force by review" apply from the first image. The
`chores containers` check is
[standards/issues/container-images-check.md](../../issues/container-images-check.md).

## Downsides

- **Pinning means bumping.** A pinned base gets no security fix until its
  Dependabot PR lands. The weekly scan (IMG-008) and treating a base's
  critical CVE as a bump, not a waiver, keep that short.
- **Registry dependency at build time.** Builds pull from `gcr.io` and
  `mirror.gcr.io` (Google). A running Container doesn't: Cloudflare runs
  the image from its own registry, where `wrangler deploy` pushed it. A
  Google outage blocks deploys of images only, and seat B or `scratch`
  is the way out. The register row for this is added after the odds plan's
  row lands (both edit the end of the same table).
- **musl.** musl's allocator is slower than glibc's for allocation-heavy
  code. If a service measures that, it can use a faster allocator crate
  rather than a bigger base.
- **No shell for debugging.** Nobody can open a shell in a running image;
  distroless has `:debug` tags with a busybox shell, used only locally,
  never deployed.
- **Debian packages inside.** The base carries Debian's `ca-certificates`
  (MPL-2.0 data), `tzdata` (public domain) and `base-files`, `netbase` and
  `media-types`. We don't publish images, so this isn't distribution, but
  IMG-008 still lists them in the license check.

## Cost at scale

Image builds run only in Push Main CI/CD for projects that have an image,
plus PR CI for a PR that changes one. A cached Rust build in the build
stage is a few minutes; our uncached trial was 75 seconds for a two-crate
binary.

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (1 image, Bear Down's odds) | $0: bases are free with no account; builds are about 5 minutes on each change to that project | GitHub Actions: free on the public repo; GitLab Free 400 minutes, so images build only on GitHub | This decision, then `chores containers` (1 thread); each image follows the template |
| 5x (about 5 images) | $0: about 25 build minutes a week, plus weekly scans of about 1 minute each | Docker Hub's anonymous pull limit, avoided by `mirror.gcr.io` | Digest-bump PRs from Dependabot, about 5 a week, auto-reviewed like other dependency PRs |
| 100x (about 100 images) | $0 for bases. Builds about 8 hours a week on hosted runners, about $0 on our own runner (forge decision 0009) or about $16 a month at $0.008 a minute | Hosted runner minutes if the repo is private; `mirror.gcr.io` fair use, so we mirror the two bases into our own registry | Group digest bumps into one PR a week; a standing check, no per-image effort |

No new vendor: Google's registry serves the default base with no account,
and Chainguard's free `static` stays a designed, unused second seat.
