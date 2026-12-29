# 0006. Build CI tools once, and compile only the code an MR changes

- Status: Accepted (Jim, 2026-11-29 18:41 UTC, on a decision card: "Accept, plus sha256 pin file on main")
- Date: 2026-11-29
- Deciders: Jim
- Asked for by: Jim, 2026-11-29 15:04 UTC: "We should try hard not to build rust in our CI. We may need to reconsider not having an artifact solution." Then 18:38 UTC: "In a parallel forge situation, with GitHub or gitlab should be fully independent of each other. The discussion about rust builds was we shouldn't be rebuilding rust unless it's actually the change being ci'ed. Standard scripts and ci operations in a rust cli should be pre built once and reused every run. The goal is to optimize our ci pipeline not just move it somewhere cheaper."

## Context

A GitLab merge request pipeline (`forge/ci/gitlab/checks.yml`) spends most of its minutes compiling Rust that the MR didn't change and installing tools that never change:

1. **The audit tools are rebuilt on every MR.** The `audit` job installs rustup, then `cargo run` builds `chores`, `threat_cli` and `cost_cli` from source, and the audit scripts build `evals` and `royalty` the same way. The gate crate (`forge/ci/gate`, MR !68) would add another. Most MRs touch none of them.
2. **Every job installs its tools from scratch.** Each job runs `apt-get`, the mise installer and `mise install` (and rustup for Rust projects) before it does any work.
3. **Each affected project's `mise run ci` rebuilds its dependencies.** Its cache is keyed by job name rather than by `Cargo.lock`, so a cold or evicted cache compiles every dependency again. The project's own crates are the change, so compiling and testing those is the job. Recompiling unchanged dependencies is not.

GitLab Free gives 400 CI minutes a month. The cost actor estimated about 450 a day at 30 MRs a day, so we can't afford this waste.

Each forge must be fully independent (Jim, 18:38 UTC). GitLab CI can't wait on GitHub Actions, a GitHub build or a store that one of them publishes, and the reverse holds too. The same goes for Forgejo once it is added.

## Decision (recommended)

1. **Compile only the code an MR changes.** Per-MR CI keeps running `mise run ci` on each forge's own runner, only for the projects the MR changes (`affected --changed-only`, as today). Nothing else in the pipeline compiles Rust.
2. **The shared Rust CLIs are prebuilt once per change and reused on every run.** That covers `chores`, `threat`, `cost`, `evals`, `royalty` and the gate. A tool is rebuilt only when its source tree on main changes. Its version key is the git tree SHA of its source paths plus `Cargo.lock` on main. Binaries are static `x86_64-unknown-linux-musl` builds made with `--locked`, so they run on any runner and in agent sessions.
3. **A prebuilt CI image per forge.** The same build makes `jimhillr-ci`, an image with Ubuntu 24.04, the pinned mise and its tools, the stable Rust toolchain with clippy and rustfmt, and the prebuilt CLIs on `PATH`. Every job starts from it, so no job runs `apt-get`, the mise installer or rustup. It is rebuilt only when `mise.toml`, the toolchain pin or a tool changes.
4. **Each forge builds and stores its own copy.** This keeps the forges independent:
   - **GitLab:** a separate project, `jim.hill.r/jimhillr-tools`. Its pipeline checks out monorepo main, builds the changed tools, and publishes them to its own Generic Package Registry and its image to its own Container Registry. The merger Worker triggers it after each merge that touches a tool path, and a daily schedule catches a missed trigger. It runs in the tools project, so the frozen bootstrap doesn't change and Jim pastes nothing.
   - **GitHub:** a `jimhillr/jimhillr-tools` repository with the same job, publishing to its own Releases and to GHCR, triggered by the push to main.
   - **Forgejo (later):** the same job and its own package registry.

   No forge reads another forge's store. One Rust command, `chores tools build`, builds and publishes for all three, so the build is defined once.
5. **An MR can't swap a tool.** Only the tools project's protected main pipeline holds the token that writes its registry (a protected CI variable on GitLab, a `tools` environment limited to main on GitHub). Monorepo MR pipelines can read the registry but never write it, so the MR's own code, its tests and `build.rs` included, can't publish a binary.
6. **Every binary is pinned by sha256 in a file on main** (Jim, 2026-11-29). `forge/ci/tools.lock` lists, for each tool and the CI image, its version key, its sha256 and the build run on each forge. CI runs only a binary whose sha256 matches that file on main, so a binary nobody reviewed never runs.
   - Builds are reproducible (musl, `--locked`, `--remap-path-prefix`, a fixed `SOURCE_DATE_EPOCH`), so GitLab's and GitHub's independent builds of one key must produce the same sha256. A mismatch is treated as tampering: neither forge's build is pinned, and an issue file is opened.
   - After a tool change merges, `chores tools pin` opens one MR that updates `tools.lock` once both forges have built it. It batches every tool that changed since the last pin, so there is at most one pin MR a day, and it counts against the 30 a day budget.
   - A pin MR that changes only `tools.lock`, where both forges' hashes agree, is low-impact. `jimhillr-reviewer` may approve it under its written rules (decision 0014). Any other pin MR goes to Jim.
7. **CI picks the version from main, never from the MR.** A job reads `forge/ci/tools.lock` from the target branch (`origin/main`) and fetches those builds from its own forge's registry. An MR that changes a tool is CI'd as that tool's own project (point 1). It becomes the shared tool only once it merges and is rebuilt, the same rule `checks.yml` follows (decision 0004). Until a new pin merges, CI keeps using the last pinned version. It never falls back to compiling.
8. **Dependencies build once per lock file.** Each project's `ci` job caches `target/` and the cargo registry under a key made of the project, its `Cargo.lock` hash and the toolchain version. Dependencies then compile only when the lock file or toolchain changes, and a normal MR rebuilds only its own crates. Cache changes are part of `checks.yml`, so they are normal MRs.
9. **Agent sessions use the same binaries.** Skills and hooks fetch a tool when the local tree matches main instead of running `cargo run --manifest-path`, which also speeds up sessions (AGENTS.md "Admin CLIs").
10. **Rust only.** The only non-Rust step is the one line of CI YAML that fetches `chores` itself (`curl` plus `sha256sum`). Everything else is a `chores` subcommand, with no new `.sh` or Python files (QUAL-404, Jim 2026-11-29).

## Amendment: no job with write keys runs a tool, and downloads are attested (2026-12-12)

Asked for by: the [adversarial review](https://github.com/jimhillr/monorepo/pull/1487), finding AR-01, picked up by Jim on 2026-12-12 ("Lets start working the action items").

Points 5 and 6 were never built. The interim store is a GitHub release per `chores/` tree (`tools-chores.yml`), and any token that writes repository contents, the agent's included, can create a `chores-*` release or replace its assets. `gate-land.yml` then checked the binary against a `.sha256` from the same release and ran it with the push keys for main on both forges. So until the tool store and `tools.lock` exist:

1. **No job that can write main runs `chores`.** The `Gate Land` job and `chores land` are removed (forge decision 0007 amendment): the merger Worker lands every change with its own code, so nothing is built or downloaded when a change lands. A future job that can write main must not run a downloaded tool either.
2. **Every prebuilt build is attested.** `tools-chores.yml` runs only on main and attests each binary with `actions/attest-build-provenance` before it publishes the release.
3. **A read-only job runs a prebuilt tool only once its attestation checks.** `all-licenses.yml`, `all-free-tier-usage.yml` and, since 2026-12-23, `pull-request-ci.yml`'s PR checks run `gh attestation verify` with `tools-chores.yml@refs/heads/main` as the only identity they accept, from `refs/heads/main` on a GitHub-hosted runner. A release without that attestation is refused: the license audit builds `chores` instead, and the minutes check fails. The `.sha256` file is no longer read. `jimhillr/workflow_tests` (`chores_binary_trust_tests.rs`) fails a workflow that downloads `chores` without this check, or that uses the `gate` environment. The `risk` and `cost` CLIs follow the same rule: `tools-clis.yml` builds and attests them on main, tagged `<tool>-<key>` with the `chores tools key` of their paths in `tools.lock`, and the PR checks accept only that workflow on main as their signer. Since 2026-12-29 it publishes `chores`, `evals` and `royalty` that way too, and the audit in a pull request's `plan` job runs all five. The `prebuilt-clis` action (`.github/actions/prebuilt-clis`) is the one place a pull request job fetches and verifies them, so a later switch to the `tools.lock` pin changes one file.
4. **Release tags still need protecting.** Immutable releases and a tag ruleset for `chores-*` are a credential change made through `infra` (`infra/issues/release-tags-and-assets-unprotected.md`, from the same review); they stop the swap, where this amendment only stops a swapped binary from running.

Post-quantum: GitHub's attestations are Sigstore signatures on ECDSA P-256, which is classical, and GitHub picks the algorithm, so they are an exception for the cryptography inventory (risk decision 0002), reason "Sigstore offers no post-quantum signing", review 2027-06-01. No job that writes main relies on it. When `tools.lock` lands (point 6), its reviewed SHA-256 pin becomes the read-only jobs' anchor and the attestation a second check.

Cost at scale: $0 Now, at 5x and at 100x: attestations are free on public repositories and add seconds to each tool build, which grows with `chores` changes, not projects. If the repository goes private (forge decision 0009), attestations need GitHub Enterprise Cloud, so the read-only jobs would move to the `tools.lock` pin instead. Claude Code effort: this one PR.

## Amendment: the build's own run vouches for a CLI, not an attestation (2026-12-29)

Asked for by: Jim, 2026-12-29: "I would like to continue trying to make our GitHub repo private." GitHub Free gives artifact attestations to public repositories only ([docs](https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations/use-artifact-attestations)), so on a private repository every check would fail and every push would compile the CLIs again. This replaces points 2 and 3 of the 2026-12-12 amendment; its point 1 stands.

1. **`tools-clis.yml` on main records each build's sha256 as a workflow artifact** of the run that built it, named by the release tag `<tool>-<key>`. Only a job inside a run can add an artifact to that run. GitHub has no API that adds one from outside, so a pull request, a fork or a token that writes releases can't make this record.
2. **A read-only job runs a CLI only when its sha256 is in such a record.** The [prebuilt-clis action](../../../.github/actions/prebuilt-clis/action.yml) is the one place that checks, for pull requests, All Licenses and the CI minutes check. It takes a record only when the run's workflow is `tools-clis.yml`, a push or a manual start on `main` of this repository began it, and its commit is one `main` has (a tag named `main` fails that). The record names the tool's version too, so an older real build can't stand in for the current one, which the attestation didn't check. Anything else is refused, and the job builds the CLI.
3. **Records last 90 days,** the most GitHub keeps on a public repository. `tools-clis.yml` runs whenever any of the five CLIs changes, and builds again a CLI whose record has under 30 days left. If nothing changed for that long, jobs build the CLI themselves: slower, never less safe.
4. **`tools-chores.yml` is gone.** All Licenses and the CI minutes check use the `chores-<key>` release, whose key also covers the libraries `chores` is built from.
5. **The CI image isn't attested either.** Jobs name it by digest in a reviewed pull request, which is the check, and it keeps BuildKit's SBOM and provenance.

Why not the two options in the to-do:

| Option | What it takes | What a leak or bad change reaches |
| --- | --- | --- |
| Run record (chosen) | No key, no extra pull request | Trusts GitHub to say which run made an artifact, as the attestation did. Reaching it takes a change landed on `main` |
| Digests in `tools.lock` on main (point 6) | A pull request and an approval after every tool change, several a day for `chores`; until it lands, every pull request builds the changed CLI | A bad pin runs in read-only jobs until reverted. Still the end state, once the [tool store](../../issues/prebuilt-binaries-off-github.md) is off GitHub |
| A signature by our own key | A new secret that only a job on `main` can read. On a private GitHub Free repository no secret can be limited to `main` | A leaked key signs any binary, for every job, until it is rotated |

What a swapped CLI could reach if this check failed: the read-only jobs' token, which sets labels and comments on pull requests, and the result of the audit. No deploy or write key, and not `main`.

Post-quantum: the record is a SHA-256 read from GitHub over TLS, with no signature, so the Sigstore ECDSA exception above ends, and CI no longer needs Sigstore's hosts.

Cost at scale: $0 Now, at 5x and at 100x. A record is under 1 KB of artifact storage, and grows with CLI changes, not projects. The check is about four GitHub API reads for each CLI, inside the job's own limit. One workflow fewer builds `chores` on each change. Claude Code effort: this one PR.

## Amendment: the `jimhillr-ci` image, built here and without the CLIs (2026-12-23)

Asked for by: [ci-shared-container-image](../../issues/ci-shared-container-image.md) (private GitHub plan, phase 2), after Jim asked on 2026-12-23 to speed CI up this credit cycle.

Point 3 is built as follows:

1. **Built in this repository**, like `tools-chores.yml` and `tools-clis.yml` already are, not in a separate `jimhillr-tools` project. `forge/ci/image/Dockerfile` ([README](../../ci/image/README.md)) is built by `.github/workflows/tools-ci-image.yml` on main and published as `ghcr.io/jimhillr/jimhillr-ci:<key>`, where the key is the git tree of `forge/ci/image`. Jobs name it by digest. GitLab's own copy, in its own registry, comes with the `checks.yml` switch, so each forge still pulls only from itself.
2. **What is in it:** Ubuntu 24.04 by digest, the packages `checks.yml` installs in every job today, mise and rustup pinned by version and sha256, and Rust stable (rustfmt, clippy, `wasm32-unknown-unknown`), Node 24 and wrangler 4 installed through mise's system config. A project that asks for the same versions installs nothing; one that adds a tool installs only that. 641 MB compressed (2026-12-23 build), under the 1.5 GB this decision assumed.
3. **The prebuilt CLIs stay out of it.** `chores` changes several times a day, so baking it in would rebuild and store a 640 MB image for each change. Jobs keep fetching the CLIs, a few seconds each, trusted by main's record of their sha256 now and by the `tools.lock` pin later.
4. **Rust stable floats with the image.** It holds the stable of its build day. When a new stable ships, a job's mise installs it on top (slower, still correct) until the image is rebuilt; Dependabot's weekly `docker` entry for `forge/ci/image` bumps the base digest, which rebuilds it.
5. **Where the container standard doesn't fit.** This is a build environment that is never deployed, so it is the one image that departs from [standards/docs/containers.md](../../../standards/docs/containers.md): IMG-001 and IMG-004 (Ubuntu with a toolchain, not distroless with one binary: the toolchain is the point), IMG-003 (nothing is copied out of an earlier stage), IMG-005 (it runs as root, as GitHub `container:` jobs and GitLab jobs do, so jobs can write caches and install a project's extra tools), IMG-009 (over 25 MB; the size is stated here and in each build's summary) and IMG-008's base signature check (Docker's official Ubuntu image isn't cosign-signed, so the digest pin is the check). It keeps IMG-002 (digest pins), IMG-006 (no secrets: the build has no token in reach), IMG-007 (built only from main, OCI labels) and IMG-008's SBOM and provenance.

6. **Why GitHub's registry, and only for GitHub's runners.** Jim uses GitHub only as a forge (2026-12-06), so GHCR is the GitHub seat's store, nothing more. While PR checks run on Actions (Jim chose "wait for cash flow", 2026-12-23), the image has to be pulled by Actions, and GHCR is the one registry Actions pulls from with its own `GITHUB_TOKEN`, so no stored registry secret enters PR CI. Cloudflare's registry (`registry.cloudflare.com`) is the store for images Cloudflare Containers run; pulling from it elsewhere needs pull credentials minted with a Cloudflare API token, which would put a Cloudflare secret into every PR job. The shared part is the Dockerfile: each seat publishes it to its own store. GitLab's jobs pull from GitLab's registry, the Containers seat from Cloudflare's, and our own runners from our own R2-backed registry ([ci-image-own-registry](../../issues/ci-image-own-registry.md)), so leaving GitHub means deleting `tools-ci-image.yml` and its package, nothing else.

Cost at scale (checked against GitHub's billing docs, `github/docs` `content/billing/concepts/product-billing/github-packages.md`, 2026-12-23): $0 Now, at 5x and at 100x. Public packages are free. For private ones, "Container image storage and bandwidth for the Container registry is currently free", with at least a month's notice before that changes. If GitHub started charging, GitHub Free includes 500 MB of package storage (shared with Actions artifacts) and 1 GB of transfer a month, pulls by Actions with a `GITHUB_TOKEN` stay free on hosted and self-hosted runners, and with no payment method on file usage is blocked, not billed: two image versions (~1.3 GB) would then go over the 500 MB, so we would keep one version or move the GitHub seat's copy off GHCR within the notice month. GitLab's registry fits in its 10 GiB. Storage grows with image versions, not projects. Saves the ~1 to 2 minutes of apt, mise and rustup in each job that switches. Claude Code effort: this PR, then one for the switch.


## Measured (2026-11-29, MRs !74 and !63)

Each pipeline took about 4 minutes of wall time and about 7 to 8 job-minutes. The child `ci` job waited for the whole `audit` job to finish, because that job also wrote the child pipeline.

| Job | Time | Where it goes |
| --- | --- | --- |
| `audit` | 138 to 148 s | ~11 s runner start, ~12 s clone, 25 s cache download and unzip, 21 s `apt-get`, 44 s audit (tools already cached, nothing compiled), 27 s cache upload |
| `ci <project>` (after audit) | 65 to 107 s | ~22 s start and clone, 14 s cache restore, ~20 s `apt-get`, the project's own checks, 12 s cache upload |
| gitleaks, osv, deps, semgrep | 22 to 53 s each, in parallel | mostly runner start, clone and `apt-get` |

So about half of every job is setup and moving the cache, and the project jobs start 2.5 minutes late.


These are estimates from the current job layout, to be measured once phase 1 lands.

| Step, per MR pipeline | Today | After |
| --- | --- | --- |
| Job setup (apt, mise, rustup) | ~1 to 2 min per job | Image pull, ~15 s |
| Audit tools | ~3 to 5 min, built from source | Fetched in seconds |
| Changed projects' `ci` | Full dependency build on a cache miss | Only the project's own crates |
| Typical 3-project MR | ~15 min | ~4 min |

## Alternatives considered

- **Move the builds to one cheaper place** (GitHub Actions on the mirror, or one Cloudflare store that all forges read). That is the first draft of this decision, and Jim rejected it: it moves the cost instead of removing it, and it ties every forge to one forge or store.
- **No pin file, trusting the write-protected registry alone.** That saves the pin MR. Jim chose the pin file so that every binary CI runs has a reviewed record on main.
- **Publish from the monorepo's own pipeline with `CI_JOB_TOKEN`.** MR pipelines get that token too, so an MR's tests could publish a binary under main's key before it merges. A separate project with a protected token closes that hole.
- **sccache with a shared remote cache.** It needs a store that every forge writes, which breaks independence, and it still compiles on a miss. The `Cargo.lock`-keyed cache in point 7 gets most of the gain.

## Cost at scale

Storage: about 6 tools x 20 builds x ~10 MB, plus 2 image versions at ~1.5 GB, so about 4 GB on each forge. GitLab Free allows 10 GiB per namespace. A cleanup policy keeps the last 20 tool builds and 2 images. GitHub is free for public repositories.

| Scale | Money | Free-tier use |
| --- | --- | --- |
| Now (27 projects, 30 MRs/day) | $0 | Tool builds ~5 min per tool change, a few a day. MR pipelines ~4 min x 30 = ~120 min/day on GitLab, down from ~450 but still over 400 a month. |
| 5x (135 projects, 150 MRs/day) | $0 for tools and storage | ~600 min/day on GitLab, so the CI minutes budget, not this design, decides. |
| 100x (2,700 projects, 3,000 MRs/day) | Storage grows with tools, not projects, so it stays ~4 GB | Minutes grow with MRs. Only own runners (decision 0002's Flux direction) keep that $0. |

Claude Code build effort: about 3 sessions (tools project and `chores tools`, CI image, `checks.yml` switch and cache keys).

This design cuts minutes per MR roughly by a factor of four. It doesn't make GitLab's 400 free minutes a month enough at 30 MRs a day. That gap needs its own decision (more minutes, fewer GitLab MRs, or an own runner), with cost options for Jim.

## Downsides

- Two new projects (`jimhillr-tools` on GitLab and GitHub) to keep working. If one is broken, its forge keeps using the last published tools and logs that it did, so MRs aren't blocked.
- The protected publish token is a credential, so it falls under decision 0010's second approval and gets a row in `secret-rotation.md`.
- After a tool change merges, MRs keep running the previous version until its pin MR merges, which can be up to a day.
- One extra MR a day at most, for pins, against the 30 a day budget.
- musl builds can behave a little differently from glibc builds (allocator speed, DNS). These are short-lived CLIs, so that is acceptable.

## Rollout

0. **Done in the MR that adds this decision:** a light `plan` job (git and jq only) writes the child pipeline, so project jobs start beside the audit instead of after it. Expected wall time drops from ~4 minutes to ~2.
1. `chores tools build`, `chores tools fetch` and `chores tools pin`, the `forge/ci/tools.lock` file, plus the GitLab `jimhillr-tools` project made through `infra` (decision 0007) with its protected token minted by Infra Mint (decision 0011). **The commands and the lock file landed 2026-12-20** (`chores tools key/build/pin/verify/fetch`, `chores` the first entry, private GitHub plan phase 2); the store and its publish job are still to do ([issue](../issues/ci-speed-phase-1-chores-tools.md)).
2. The `jimhillr-ci` image, and `checks.yml` switched to it: no rustup, and tools fetched instead of built. **The image landed 2026-12-23** (amendment above); the switch is still to do ([issue](../../issues/ci-shared-container-image.md)).
3. `Cargo.lock`-keyed caches for the project `ci` jobs, and minutes measured before and after.
4. The GitHub `jimhillr-tools` repository with the same job, then Forgejo when it arrives. Update `forge/docs/cost.toml` and the radar entries for the registries.
