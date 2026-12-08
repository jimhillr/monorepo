# Plan: a software bill of materials and a cryptography inventory

- Decision: [risk 0002](../decisions/0002-post-quantum-cryptography.md)
  (proposed)
- Asked by: Jim, 2026-12-04: "We should also design tooling for Bill of
  materials and encryption inventories."
- Domain: risk. Owner: `risk-reviewer` (today `threat-reviewer`, Jim).
- Kind: tooling, in the dev plane. No service, no vendor, no network.

## Goal

Answer two questions about the whole repo, from files alone, in seconds:

1. **What are we made of?** Every crate, npm package, pinned tool,
   GitHub Action and hosted vendor each project depends on, with its
   version, license and source. This is the **software bill of materials
   (SBOM)**.
2. **What cryptography do we use, and is it post-quantum?** Every
   algorithm, protocol, key and certificate each project uses, directly or
   through a dependency or a vendor, and whether it survives a quantum
   computer. This is the **cryptography inventory** (a CBOM, cryptographic
   bill of materials).

Both are the NSA advisory's first action ("inventory") and the basis for
the post-quantum rule's ratchet.

## Format

Both are [CycloneDX 1.6](https://cyclonedx.org/specification/overview/)
JSON, one document per project. CycloneDX is an OWASP and Ecma standard
that GitHub, Dependency-Track and most scanners read, and 1.6 added the
CBOM fields (`cryptographic-asset` components with `cryptoProperties`
for algorithms, certificates, key material and protocols). One format for
both means one writer, and anyone can feed our files into other tools
later. SPDX is the other standard; we can add an SPDX export if a buyer
or a promotion gate asks for it.

We also print a short Markdown summary for people and agents, because a
CycloneDX file is not something Jim reads.

## Design

```mermaid
flowchart LR
  subgraph Inputs["Committed files (no network)"]
    CL[Cargo.lock]
    PL[package-lock.json]
    MT[mise.toml]
    WF[.github/workflows/*.yml]
    DT[standards/radar/detectors.toml]
    SRC[source files]
    TT[docs/threat.toml crypto entries]
    CAT[risk/crypto/catalog.toml]
  end
  CL & PL & MT & WF & DT --> SBOM[chores sbom]
  SBOM --> CBOM[chores crypto-inventory]
  SRC & TT & CAT --> CBOM
  SBOM --> OUT1[project SBOM, CycloneDX]
  CBOM --> OUT2[project CBOM, CycloneDX]
  CBOM --> SUM[Markdown summary]
  CBOM --> RAT[PQC ratchet check]
```

### `chores sbom`

A new `chores` command (Rust, no network, like every `chores` command).

- **Rust crates** from every `Cargo.lock` the project owns: name, version,
  source (crates.io, git, path) and checksum, as `pkg:cargo/...` purls.
  `cargo metadata --offline` is not needed: the lockfile has all of it,
  and parsing it with the `cargo-lock` crate avoids a build. Licenses come
  from the `~/.cargo/registry` copy when present, and are left blank
  otherwise (a later phase can add `cargo metadata`).
- **npm packages** from each `package-lock.json` (v3), as `pkg:npm/...`,
  with `dev` flagged so a production view can drop them.
- **Tools** pinned in `mise.toml` (Rust toolchain, node, wasm-bindgen,
  lefthook), as `pkg:generic/...`.
- **GitHub Actions** the project's workflows use, with the pinned commit
  SHA, as `pkg:github/...`. SEC-005 already insists on the pin.
- **Vendors and hosts** from the tech radar detectors
  ([decision 0037](../../../standards/docs/decisions/0037-technology-facet.md)):
  Cloudflare Workers, Pages, D1, Auth0, PostHog, as `service` entries, so
  the bill of materials names what we run on, not only what we compile.
- Direct versus transitive comes from the lockfile's dependency graph,
  written as CycloneDX `dependencies`.

```bash
c sbom --project cookbook              # one project, CycloneDX JSON to stdout
c sbom --all --out target/sbom/        # every project, one file each
c sbom --project cookbook --summary    # Markdown: counts, direct deps, vendors
```

### `chores crypto-inventory`

Reads the SBOM above, then adds the cryptography from four sources:

1. **A crate and package catalog**, `risk/crypto/catalog.toml`, committed
   and owned by the risk domain. It maps each known crypto crate or
   package (and the features that switch algorithms on) to what it
   provides, for example:

   ```toml
   [[crate]]
   name = "rustls"
   provides = ["tls-1.2", "tls-1.3"]
   # Which provider decides the key exchange groups.
   [[crate.when]]
   with = "aws-lc-rs"
   kex = ["X25519MLKEM768", "X25519", "P-256", "P-384"]
   [[crate.when]]
   with = "ring"
   kex = ["X25519", "P-256", "P-384"]

   [[crate]]
   name = "rsa"
   provides = ["RSA"]

   [[crate]]
   name = "ml-kem"
   provides = ["ML-KEM-512", "ML-KEM-768", "ML-KEM-1024"]
   ```

   And an **algorithm table** in the same file, giving each algorithm its
   family, its CycloneDX `primitive`, its classical security level, its
   NIST quantum security level and a verdict:

   | Verdict | Meaning | Examples |
   | --- | --- | --- |
   | `pq` | Post-quantum | ML-KEM-1024, ML-DSA-87, SLH-DSA, LMS |
   | `hybrid` | Post-quantum combined with classical | X25519MLKEM768 |
   | `sym-ok` | Symmetric or hash at a size that stays safe | AES-256, ChaCha20, SHA-384, SHA-512, HMAC-SHA-256 |
   | `sym-weak` | Symmetric or hash that quantum search weakens below our bar | AES-128, SHA-256 in signatures we choose |
   | `classical` | Public-key, broken by a quantum computer | RSA, ECDSA, Ed25519, X25519 alone, P-256 |
   | `broken` | Broken today | MD5, SHA-1 for signatures, RC4, 3DES |

2. **A source scan.** Rust, TypeScript and workflow files are searched
   for algorithm names and API calls the catalog lists (`RS256`,
   `Algorithm::ES256`, `crypto.subtle.sign`, `Sha256::new`,
   `ssh-keygen -t rsa`). Each hit becomes an occurrence with file and line,
   linked to the CycloneDX component. It is a text scan, so the catalog
   lists precise patterns and a project can mark a false positive with a
   `crypto-inventory: ignore <reason>` comment on the line.
3. **Declared vendor crypto** in each project's `docs/threat.toml`, a new
   optional `[[crypto]]` table, for what no file shows: "Auth0 signs our
   ID tokens RS256", "Cloudflare terminates TLS with X25519MLKEM768 to
   browsers", "GitHub App JWTs are RS256". The threat model already lists
   surfaces and secrets, so crypto belongs beside them:

   ```toml
   [[crypto]]
   what = "Auth0 ID and access tokens"
   algorithm = "RS256"
   by = "vendor:auth0"
   exception = "Auth0 offers no post-quantum signing"
   review = "2027-06-01"
   ```

4. **Keys and certificates by name only.** Secret names in
   `standards/settings.toml` and `threat.toml` that hold keys (the gate
   App key, the agent App key) are listed with their algorithm and
   rotation date, never with a value. The command never reads a key file;
   SEC-002 already keeps them out of git.

Outputs:

```bash
c crypto-inventory --project cookbook             # CycloneDX CBOM JSON
c crypto-inventory --all --summary                 # Markdown table per project
c crypto-inventory --check                         # the ratchet, for the audit
```

The Markdown summary lists, per project: each `classical` and `broken`
use (with file, line or vendor), its verdict, whether it is an approved
exception, and the fix the catalog suggests ("switch rustls to
aws-lc-rs").

### The ratchet (PQC checks)

| Code | What fails | Where | Since |
| --- | --- | --- | --- |
| PQC-001 | A project has more `classical` public-key uses (not exceptions) than its baseline in `risk/crypto/baseline.toml` | `//:audit` through `chores crypto-inventory --check`, so hooks and PR CI for affected projects | Phase 3, as a warning |
| PQC-002 | A `broken` algorithm anywhere | Same | Phase 3, as an error |
| PQC-003 | An exception past its `review` date, or with no reason | Same | Phase 3, as a warning |
| PQC-004 | A crypto crate or package the catalog doesn't know, so its algorithms can't be judged | Same | Phase 3, as a warning |

The baseline only shrinks, like `standards/python-files.toml`: lowering a
count updates the file in the same PR, and raising it needs an exception
Jim approves (a `needs-human` PR).

### Where the files go

- **Committed:** the catalog, the baseline and each project's
  `[[crypto]]` entries. They are hand-written facts and rules.
- **Not committed:** the SBOM and CBOM documents and the summary. They
  are generated, and like the issue index they are made by a command,
  not committed. The weekly run uploads them as a workflow artifact, and a
  release attaches its project's SBOM, so a deployed version can be
  traced to its bill of materials, next to `/version.json`.
- **Never:** key material, secret values or private keys. The tool reads
  names only.

### Who uses it

- **Agents and actors.** The risk actor ([actors.md](../../../standards/docs/actors.md))
  reads the summary instead of grepping 40 lockfiles, and files one issue
  per project gap.
- **Dependency advisories.** The SBOM gives the SEC-003 and SEC-004 work
  one list to check a new CVE against ("do we ship crate X at version Y
  anywhere?").
- **Promotion.** A product's promotion deck
  ([product-lifecycle.md](../../../standards/docs/product-lifecycle.md))
  can attach its SBOM and its post-quantum status as part of the security
  gate.
- **Pane.** Later, pane shows each project's post-quantum share as a
  scorecard line.

## Phases

| Phase | What | Needs | Money |
| --- | --- | --- | --- |
| 0 | Jim reviews this plan and [risk 0002](../decisions/0002-post-quantum-cryptography.md); the rule lands in `security.md` and `AGENTS.md` | Jim | $0 |
| 1 | `chores sbom` for Cargo and npm lockfiles, CycloneDX 1.6 JSON plus `--summary`; tests on fixture lockfiles | A code PR | $0 |
| 2 | `chores crypto-inventory` with `risk/crypto/catalog.toml`, the source scan and `[[crypto]]` in `threat.toml`; the first full run, attached to the PR, and one issue file per project gap | A code PR, the threat model schema change | $0 |
| 3 | The ratchet: `risk/crypto/baseline.toml` from the first run, PQC-001 to PQC-004 in `//:audit` as warnings, weekly run uploading the documents | A code PR | $0 |
| 4 | Tools, Actions and vendors in the SBOM; release workflows attach each project's SBOM | A code PR | $0 |
| 5 | Migrations: each `ring` project moves to `aws-lc-rs` with `prefer-post-quantum`; the baseline shrinks with each one | One PR per project | $0 |
| 6 | PQC-001 and PQC-003 become errors once the migrations are done | A small PR | $0 |

## Cost at scale

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (about 30 projects; 33 Cargo, 7 npm lockfiles) | $0 | GitHub Actions minutes: a few seconds per PR for changed projects (parsing, no build); a weekly full run of about 2 to 5 minutes, about 20 minutes a month | Phases 1 to 4: 4 to 6 sessions. Phase 5: about 9 sessions, one per project on `ring`. Catalog upkeep: minutes when a new crypto crate appears (PQC-004 says when) |
| 5x (about 150 projects) | $0 | Weekly run 10 to 20 minutes, about 80 a month, still well inside the free minutes | Same build. Catalog grows slowly because projects share crates. A weekly risk actor run reads the summary: 1 session a week |
| 100x (about 3,000 projects) | $0 for the tool. A hosted SBOM service (Dependency-Track self-hosted on our infrastructure, or a vendor) may be worth it for search across versions, and would need Jim's sign-off | The weekly run passes an hour; shard it by project and run only changed projects in PR CI | Exceptions and catalog review become a standing weekly actor, 2 to 3 sessions a week |

## Downsides

- **A text scan misses things and finds things.** Algorithm choices made
  at runtime, or hidden behind a generic name, are missed; comments and
  test fixtures are found. The catalog of crates catches most real use,
  the ignore comment handles false hits, and the inventory says it is a
  floor, not a proof.
- **The catalog needs upkeep.** A new crypto crate is unknown until
  someone adds it. PQC-004 makes that visible instead of silent.
- **Vendor crypto is declared, not observed.** If Auth0 changes its
  algorithm, our `[[crypto]]` entry is stale until review. The weekly live
  threat check can later read the JWKS `alg` field and the TLS group from
  live endpoints to confirm it.
- **CycloneDX 1.6 CBOM fields are young.** Few tools read them yet. The
  Markdown summary is what we use day to day; the CycloneDX files are for
  later and for others.
- **More in `chores`.** Two more commands in a crate every CI run builds.
  Both are parsing only, with `cargo-lock` and `serde_json` as the new
  dependencies.

## Not in scope

- Scanning container images or binaries; we ship none today.
- Signing the SBOMs (a later step, with ML-DSA once a maintained Rust
  crate signs in a standard format).
- Changing any running system: the migrations in phase 5 are their own
  PRs.
