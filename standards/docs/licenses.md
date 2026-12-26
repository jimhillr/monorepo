# Licenses

Jim, 2026-12-09, while reading the license for Cedar: "we should likely do
a license audit at some regular interval. So based on the work we did for
SBOM and tech radar, we should always verify licenses and an attributions
we need to do."

Every crate, npm package and vendored asset we depend on carries a license
our policy allows, and we know what each one asks of us when we ship it.
The policy is [`standards/licenses.toml`](../licenses.toml); `chores
licenses` checks the repo against it.

## The policy

[`standards/licenses.toml`](../licenses.toml) lists the allowed licenses by
SPDX id and says what each one owes for what we ship:

| Owes | Meaning | Examples |
| --- | --- | --- |
| `nothing` | Keep nothing | 0BSD, CC0-1.0, MIT-0, Unlicense, BSL-1.0, Zlib, our own work (`LicenseRef-jimhillr`) |
| `notice` | Ship the copyright and license text | MIT, ISC, BSD-2-Clause, BSD-3-Clause, Unicode-3.0, OFL-1.1 (fonts), CC-BY-4.0 |
| `notice-file` | As `notice`, plus the package's NOTICE file (Apache-2.0 section 4d) | Apache-2.0, such as Cedar if we adopt it |
| `source` | As `notice`, plus the source of the licensed files, changes included | MPL-2.0 |

It denies by default. Strong and network copyleft (GPL, AGPL, and LGPL for
our statically linked Rust and WebAssembly), source-available licenses
(BUSL, SSPL, Elastic, Commons Clause) and non-commercial ones (CC-BY-NC)
are not on the list, because they would put terms on our own code or stop
a product from charging. A package offered under `A OR B` passes when
either is allowed, and we take the branch that owes least; `A AND B` needs
both and owes what both owe.

Changing the policy (adding a license) is Jim's call: the PR gets
`needs-human`, with the reason in a comment beside the line.

## Each project's `docs/licenses.toml`

A project needs this file only when it vendors assets or has an exception
(examples: [design_system](../../design_system/docs/licenses.toml),
[luggage](../../luggage/docs/licenses.toml)).

- **`[[asset]]`**: a file no lockfile names, such as a font. `name`,
  `files` (paths from the project folder, `*` within a file name),
  `license` (SPDX, or `LicenseRef-jimhillr` for our own work), and for
  third-party work its `source` URL and the `license_file` shipped beside
  it.
- **`[[exception]]`**: a package whose metadata is missing or wrong.
  `package`, optional `version`, the `license` it really carries (read from
  its files) and the `reason`. A license the policy doesn't allow also needs
  `approved = "Jim, YYYY-MM-DD"` (a `needs-human` PR), or `pending` naming
  the issue file that removes the package: while that issue is open the
  finding is a warning, and once it closes the package must be gone.

## The check

`chores licenses` reads:

- **Rust crates** through `cargo metadata --locked` beside each tracked
  `Cargo.lock` (it downloads crate manifests, so it needs crates.io).
  Our own path crates are skipped. A crate is *shipped* when the
  workspace reaches it through normal dependencies, not dev or build ones.
- **npm packages** from the `license` npm writes into each
  `package-lock.json` entry; `dev` ones are not shipped.
- **Vendored assets**: every tracked file with an extension in
  `asset_extensions` (fonts today), outside `skip_dirs` (`athenaeum`, test
  fixtures).

`--summary` prints a Markdown table per project: packages, shipped, and how
many owe a notice, a NOTICE file or source. `--notices <project>` prints
the third-party notices for one project's shipped packages and assets, the
input for the notices each app ships.

It runs in three places:

- **`mise run //:audit`** (hooks and PR CI) runs `--offline`: npm, assets
  and the config files, no network.
- **[All Licenses](../../.github/workflows/all-licenses.yml)** runs the
  whole audit on a pull request that changes a lockfile, a `Cargo.toml`, a
  font, a `docs/licenses.toml` or the policy
  (only the changed projects' Cargo lockfiles, all of them when the policy
  changes), on the push to `main`, and weekly (Mondays 14:40 UTC). Its
  badge is the "Licenses" row in
  [repo-health.toml](../repo-health.toml), so the README and pane show it.
- By hand: the command in [AGENTS.md](../../AGENTS.md#dev-commands)
  (`chores licenses`).

The [SBOM plan](../../risk/docs/plans/2026-12-sbom-and-crypto-inventory.md)
reads the same lockfiles; when `chores sbom` lands it takes each
component's license from this check.

## Rules

| ID | Rule | Level |
| --- | --- | --- |
| LIC-001 | Every third-party package and asset carries a license `standards/licenses.toml` allows (or an approved exception). | Error; a warning while an exception's `pending` issue is open |
| LIC-002 | Every package declares an SPDX license expression, or has an `[[exception]]` naming the real one. | Error |
| LIC-003 | Every vendored asset is claimed by an `[[asset]]`, and a third-party one names its source and a license file that exists. | Error |
| LIC-004 | `standards/licenses.toml` and each `docs/licenses.toml` parse, and every exception gives a reason. | Error |
| LIC-005 | An `[[asset]]` pattern matches a tracked file, and an exception names a package a lockfile still has. | Warning |
| LIC-006 | Every lockfile can be read (`cargo metadata --locked` succeeds, so the `Cargo.lock` is up to date). | Error |

New versions reach the lockfiles these rules read through Dependabot, which
waits 7 days after a release before it bumps one (`cooldown`, SEC-006 in
[security.md](security.md#dependencies)); security updates don't wait. A
license change in a new release lands as a reviewed bump that this check
runs on.

## Not covered yet

Tracked in [standards/issues/license-attributions-in-shipped-apps.md](../issues/license-attributions-in-shipped-apps.md):
shipping the generated notices (and Apache NOTICE files) inside each
deployed app and checking they are there, and the licenses of CI tools
pinned in `mise.toml` and GitHub Actions.
