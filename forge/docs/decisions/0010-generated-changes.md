# forge decision 0010: auto-approve signed generated changes by what they touch

- Status: Proposed (waiting on Jim)
- Date: 2026-12-07
- Deciders: Jim
- Asked by: Jim, 2026-12-07 02:54 UTC: "Pane can likely just have
  everything stored in the repo ... Lets try very hard not to have a
  database for any features", then 02:55 UTC: "To make that super robust we
  need efficient auto-approvals for specific kinds of commits and a way to
  flag those commits. For example pane will need a way to make commits that
  are guaranteed to be safely auto-approved because it's generated code
  from well known code paths." And 03:18 UTC: "How can we guarantee that a
  'generated' commit comes from a trust source? I think we likely need to
  sign the commit with keys that only our codebase knows about. Let's
  include in the design how services get signing keys and how those keys
  can be used by our reviewer to guarantee our services produced the
  commits. Maybe we extend our broker somehow to provide git signing keys?"
- Related: [decision 0005](0005-machine-identities.md),
  [decision 0008](0008-reviewer-runner-and-private-github.md),
  [decision 0009](0009-private-github.md),
  [standards decision 0014](../../../standards/docs/decisions/0014-faster-pr-approvals.md),
  [secrets decision 0001](../../../secrets/docs/decisions/0001-secrets-domain.md),
  [risk decision 0002](../../../risk/docs/decisions/0002-post-quantum-cryptography.md),
  [reviewer Worker](../../reviewer/README.md),
  [shared check](../../ci/gate/src/generated.rs)

## Context

If pane and other services keep their data as files in the repo instead
of a database, every write is a pull request that has to land on `main`
through the gate. Today the reviewer Worker auto-approves only
product-plane agent PRs and safe Dependabot bumps, so a pane write (pane
is in the dev plane) would wait for Jim. A label or a "trust me" line
can't make that safe: anyone who can open a PR can add one. GitHub's own
"Verified" badge doesn't help either: GitHub signs every commit made
through its API, by anyone with write access, so it says nothing about
which of our services made it.

## Decision

Two independent locks, both required: **what** the diff touches (points 1
and 2) and **who** produced every commit, proved by a signature only our
services can make (points 3 to 6).

1. **Safe by what the diff touches.** A generated change is approved only
   when every file it touches, renames' old names included, is a data file
   (`.toml`, `.json`, `.jsonl` or `.csv`) under a glob its generator
   declared, within the generator's file and line caps, and only in the
   plain `change` domain (never `docs`, `cost`, `risk`, `minting` or any
   other). Such a change can't touch code, so the CI that runs on it is
   main's own build, tests and validators, and each data folder has a Rust
   schema its project's CI checks on every PR (regenerating and comparing
   where a file is derived from other repo files).
2. **Declared on main, Jim-only.** Each generator is a
   `[generators.<name>]` entry in
   [`standards/reviewers.toml`](../../../standards/reviewers.toml): the
   GitHub App login that opens its PRs, its path globs and caps. The
   reviewer and the gate read the file from `main`, never from the
   change, and a change to it is in the `minting` domain, so only Jim can
   add or widen a generator. The code refuses any glob outside one named
   project folder, under `standards`, `forge`, `infra`, `tofu_state`,
   `secrets`, `risk`, `threat`, `auth_sdk`, `deploy` or `issues`, under a
   `docs/` folder, on a build, deploy or policy file name, or without a
   data file type, and fails the whole generator closed if any glob
   breaks a rule. The flag (a `generated/<name>/` branch in this
   repository and a `Generated-by: <name>` line) only routes the change to
   this rule.
3. **Every commit is signed, hybrid.** Following risk decision 0002, each
   commit carries two signatures over the same bytes (the commit object
   without its signature header and without the trailer below), and both
   must verify:
   - an **Ed25519 SSH signature** in git's own `gpgsig` header, so
     `git log --show-signature` and any git host understand it; and
   - an **ML-DSA-65 signature** (FIPS 204) in a
     `Jimhillr-Signature: ml-dsa-65 <cert> <sig>` trailer, so the
     provenance holds against a quantum attacker too.
   The service builds the signed commit object itself and pushes it over
   git's smart HTTP protocol with the same Rust code the gate already
   uses to land (`forge_commit` and `forge/merger`'s wire module), so it
   needs no git binary and works the same on GitHub and GitLab. Then it
   opens the PR on one forge with that forge's API.
4. **The broker issues short-lived signing certificates, never keys.**
   The secrets broker (`jimhillr-secrets`) gets one new route for every signer (services and the gate),
   `POST /sign-cert`, which fits Jim's rule that it only issues
   credentials:
   - The service makes a fresh Ed25519 and ML-DSA-65 key pair in memory
     for each batch of commits and sends only the two public keys, with
     its own service credential (its Cloudflare Access service token,
     per the zero-trust rule in [secrets/AGENTS.md](../../../secrets/AGENTS.md)).
   - The broker checks the service may sign for that generator, from an
     allow list in `secrets/service/` (the `secrets` folder is protected,
     so only Jim widens it), and returns an **SSH user certificate**
     (principal `generator:<name>`, valid 15 minutes, key id = a serial
     it logs) and a matching **ML-DSA certificate** (our small format:
     the CA's ML-DSA-65 signature over the principal, public key, valid
     window and serial).
   - The service signs its commits and drops the private keys. Nothing
     long-lived that can sign ever leaves the broker, and a stolen
     certificate is useless without the private key that never left the
     service's memory, and stale after 15 minutes.
5. **Two certificate authorities, held only by the broker.** An Ed25519
   SSH CA and an ML-DSA-65 CA. Infra Mint generates them and pipes the
   private keys straight into broker Worker secrets (secrets rules: never
   in git, never in state, nobody sees them), after Jim approves the run
   in `infra-credentials`; this is credential work, so Jim approves it
   twice like every credential change. Their **public** keys go in a
   `[signing_ca]` table in `standards/reviewers.toml` (Jim-only).
   - **Rotation:** yearly, and on any suspicion. The table holds a list of
     keys per algorithm, so a new CA is added, the broker switches, and the
     old key is removed a day later, with no gap.
   - **Revocation:** certificates expire in 15 minutes, so most revocation
     is waiting. For an emergency the table has `revoked_serials`, and
     removing a CA's public key from `main` (one Jim-approved PR) stops
     every generated approval at once.
   - Both rows go in the cryptography inventory; neither is a
     classical-only exception, since every commit is hybrid.
6. **The reviewer and the gate verify, offline.** The PR's commits
   (`pulls/{n}/commits`, one call the reviewer already makes) carry each
   commit's signature and signed payload, so no extra calls are needed.
   For every commit the check parses both certificates, chains each to a
   CA key in `[signing_ca]`, requires principal `generator:<name>`
   for this generator, a serial not in `revoked_serials`, a commit time
   inside the certificate's window and a review no more than 24 hours
   after it ended, and verifies both signatures. Pure Rust (RustCrypto's
   `ssh-key` and `ml-dsa` crates), so it runs in the Workers and natively
   in tests. The gate's merger runs the same check before it counts the
   reviewer's approval.
7. **Red flags stay Jim's.** A blocking label (`needs-human`, `cost`,
   `credential-change`, `security`, `human-review`), an outstanding
   change request, a draft or a conflict stops it, as for every rule.
   Credentials and secrets are never data a generator writes.
8. **The gate signs every commit it lands on main** (amended 2026-12-24:
   the SSH half uses one long-lived key that both forges can verify,
   [decision 0022](0022-gate-signs-with-one-ssh-key.md); the ML-DSA half
   stays as below), with the same
   scheme: a 15-minute certificate for principal `gate:main` from the
   same broker and CAs, signing the landing commit before it pushes the
   same bytes to both forges. Today it does not: `forge/merger` builds the
   landing commit unsigned, and `chores land` (its CI fallback) turns
   signing off. Once it does, anything that reads `main` (the gate before
   it builds on main, the deploy guard before it deploys, a weekly audit)
   refuses a main commit that isn't signed by `gate:main`, so a stray
   write to `main` on either forge is caught by the commit itself, not by
   comparing the two forges. Break-glass landings get their certificate
   the same way, logged by the broker
   ([issue](../../issues/gate-signs-main-commits.md)).
9. **Fails closed until it's all built.** The shared check
   [`ci_gate::generated`](../../ci/gate/src/generated.rs) ships now with
   the path rules (1, 2) and a signature step that refuses every change
   until the verifier (6) lands. So even a declared generator gets
   nothing approved before signatures are checked. No generator is
   declared yet.

## Why our own GitHub App isn't proof enough

Jim, 03:20 UTC: "Will our services need a new github app? Is using the
fact that it is from a known github app that we own good enough. Do
github apps sign their commits?"

- **Does GitHub sign App commits?** Only commits made through GitHub's
  REST or GraphQL API, and those GitHub signs as itself (`web-flow`),
  for whoever makes the call. Any account with write access can make
  such a commit, and the author and committer it names are fields the
  caller fills in. A `git push` with an App token is not signed at all.
  So "Verified" proves GitHub made the commit, not which of our services
  asked for it.
- **Is a known App good enough?** It shows who *opened* the PR, but
  anyone who can push to the repo (any agent) can add commits to that
  PR's branch, and the reviewer only sees an author name. It also exists
  only on GitHub, while Jim's rules are to use GitHub only as a forge and
  keep both forges equal. Our own signature lives inside the commit
  object, so it means the same on GitHub, GitLab and a future Forgejo.
- **Do services need a new App?** Yes, for opening PRs: one GitHub App
  (and one GitLab service account) per generator, with only Contents and
  Pull requests write on this repository, minted through the broker like
  the agent's tokens. It is least privilege and routing (the reviewer
  picks the rule by it); the broker-issued signature is the proof.

## Phases

Each later phase is an issue file:

1. This PR: the decision, path rules and fail-closed signature step.
2. secrets: CA keys by Infra Mint, `[signing_ca]`, `POST /sign-cert` and
   its allow list ([issue](../../../secrets/issues/generator-signing-certs.md)).
3. forge: the gate signs its landing commits, and `main` readers refuse
   unsigned ones ([issue](../../issues/gate-signs-main-commits.md)).
4. forge: the signature verifier in `ci_gate::generated`, used by the
   reviewer and the merger, and GitLab parity
   ([issue](../../issues/generated-changes-signatures-and-gate.md)).
5. pane: its App and data schema test, then signed, batched generated PRs
   ([phase 1](../../../pane/issues/generated-changes-app-and-schema.md),
   [phase 2](../../../pane/issues/generated-changes-open-prs.md)).

## Options

| Option | Money a month now | Verdict |
| --- | --- | --- |
| A. Declared data paths plus hybrid commits signed with broker-issued 15-minute certificates (chosen) | $0 | Both locks must fail before anything lands unreviewed, and even then only valid data in declared paths |
| B. Paths plus the generator App's identity only | $0 | Anyone with write access can push to or forge commits on its branch |
| C. Long-lived signing key in each service | $0 | A leaked key works until someone notices; no post-quantum half |
| D. Sigstore `gitsign` (keyless, Fulcio and Rekor) | $0 public instance | New vendor and OIDC dependency, classical only, transparency log public |
| E. GitHub's "Verified" badge | $0 | GitHub signs any API commit by anyone with write access |
| F. A label or description flag alone | $0 | Anyone who can open a PR can add it |
| G. Keep a database for pane | $0 on D1 Free | Against Jim's 02:54 UTC rule; data out of agents' sight |

## Cost at scale

Per batch: one broker request; per commit: two signatures (an ML-DSA-65
signature is 3,309 bytes, about 4.5 KB in the trailer), verified in
milliseconds. Each generated PR costs one CI run of the project that owns
the data and one gate landing.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 31 | $0 | MR budget (`chores mr-budget`) and gate writes, 20 an hour; about 10 to 50 generated PRs a day fits | This PR, then about 6 PRs (broker, verifier, pane) |
| 5x | 155 | $0 | Gate writes and CI runs: generators batch, one PR per generator every few minutes; broker requests stay in the hundreds a day | About 1 PR per new generator |
| 100x | 3,100 | $0 on Workers Free if batched; Workers Paid $5 if not | Gate landing rate (one at a time): batch harder or move to per-project data branches; Worker CPU for ML-DSA verify, about 1 ms each | About 1 PR per new generator, plus batching work |

## Downsides

- Each write still takes a CI run and a gate landing, minutes not
  milliseconds, so generators must batch and pane shows "saving" until its
  change lands. Claims stay on their data branch.
- The broker becomes the root of generated-change trust: while it is down
  no service can sign, and its CA secrets are now the most sensitive values
  it holds, so its audit log and alerts issue matters more.
- Git tools and GitHub show our SSH signatures as unverified (they don't
  know our CA), and only our own verifier reads the ML-DSA trailer.
- Each commit message grows by about 4.5 KB.
- Data in the repo is public while the repository is; nothing private or
  personal can be generator data until decision 0009 makes it private.
