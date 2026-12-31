# Standards Documentation

This directory contains development standards and guidelines for the monorepo.

## Quick Links

- [User trust comes first](./user-trust.md) - User trust, privacy and safety outrank every other standard, cost and speed included
- [Code quality](./code-quality.md) - The QUAL rules for design, code, APIs and each language, and the ratchet that keeps them green
- [Configuration](./configuration.md) - Configuration file standards
- [Decisions](./decisions/README.md) - Repo-wide decision records
- [Documentation](./documentation.md) - Documentation standards
- [Sending email](./email.md) - Sender name, address, SPF, DKIM, DMARC and reply rules (EML-1xx) for any mail we send
- [Privacy promises](./privacy-promises.md) - Every privacy promise is a feature: self-serve delete, 90 days to undo then erased, backups honor deletes (PRIV rules)
- [People in databases](./account-ids.md) - Account IDs, never emails; an email lives only on an open request or invitation (PID rules)
- [Agreements](./agreements.md) - One live version of anything people agree to: the version kept in the product's database, everyone asked again when it changes (AGR rules)
- [Project isolation](./project-isolation.md) - Every project independent; shared live resources documented with migration guides
- [Product identity](./product-identity.md) - Each product's name, address, mail and look in one file, `docs/product.toml`, read at build time (ISO-006 to ISO-009)
- [Copyright line](./copyright.md) - Every site and product shows who holds the copyright, with a year that stays current (COPY rules)
- [Cost](./cost.md) - Each project's cost analysis (`docs/cost.toml`), the cost check and how an expense is approved
- [Evals](./evals.md) - Product requirements (`docs/requirements.md`) and the evals that check them (`evals.toml`)
- [Money](./money.md) - The financial ledger's monthly statements and the runway, written by `cost money`
- [Big files](./big-files.md) - Files of 1 MiB or more and big binary types go in Git LFS, checked by `chores big-files` (BIG rules)
- [Container images](./containers.md) - One static Rust binary on distroless static, built in a separate stage, pinned by digest, non-root (IMG rules)
- [Formal verification](./formal-verification.md) - Kani proofs over risk-critical code (FV rules): which crates, the 5% floor that only rises, and how to write a harness
- [Files that merge](./files-that-merge.md) - How to lay out files so parallel pull requests rarely collide (FTM rules)
- [Free Tiers](./free-tiers.md) - Free tier limits of every service we use, and the guards that keep us inside them
- [Glossary](./glossary.md) - Terms with a specific meaning in this repo (risk, forge, gate, domain, planes and more), for agents to read before writing
- [Git hooks](./git-hooks.md) - lefthook hooks that run the CI checks before every commit and push
- [Infrastructure as code](./infra.md) - Dashboard settings as code in `infra`: adding a resource, the plan guards, state, drift, and when IaC may delete
- [Issue Management](./issue-management.md) - Issue tracking and TODO conventions
- [Runbooks](./runbooks/README.md) - Step-by-step runbooks for every task only a person can do
- [Naming](./naming.md) - Naming conventions
- [Name check](./name-check.md) - Trademark, restricted-word and language checks for every name people see
- [Every name can change](./name-mutability.md) - Fixed-name resources get IDs and a record of what they are for, and a project renames in one PR
- [Spelling](./spelling.md) - American English everywhere, checked by typos in the audit (SPL rules)
- [Subdomains](./subdomains.md) - Any deployed app may be served at `<project>.jimhillr.com`, added as code in infra's zones.rs (SUB rules), and how to add one
- [Planes and kinds](./planes.md) - Dev, shared and product planes, the service, library and tooling kinds, and the rules on what may call what
- [System diagrams](./system-diagrams.md) - Living vendor/location/workload diagrams for the dev plane and the product-plane best-practice template
- [Plans](./plans/) - Repo-wide plans, such as [feedback on every change](./plans/2026-11-deploy-feedback.md), the [eval engine](../../evals/docs/plans/2026-11-eval-engine.md), the [cost check](../../cost/docs/plans/2026-11-cost-check.md), [cost tracking](../../cost/docs/plans/2026-11-cost-tracking.md), the [threat check](../../risk/docs/plans/2026-11-threat-check.md), the [design system](../../design_system/docs/plans/2026-11-design-system.md), [resource cleanup](./plans/2026-11-resource-cleanup.md), [code quality](./plans/2026-11-code-quality.md), [baked skills](../../chores/docs/plans/2026-11-baked-skills.md) and [revenue](../../cost/docs/plans/2026-11-revenue-402.md)
- [Product lifecycle](./product-lifecycle.md) - Every project starts on a jimhillr.com subdomain; the promotion gates and review deck a product needs for its own domain
- [Performance](../../performance/README.md) - The performance domain's rules (PERF IDs): Worker load evals on a local Worker, production metrics, timed flows, Worker size and queries
- [Pull Requests](./pull-requests.md) - How every PR is driven to merge or close
- [Repo health](./repo-health.md) - The README's health badges, and how PR triage checks them and fixes what is red
- [Scheduled tasks](./scheduled-tasks/) - The exact prompts of the Claude scheduled tasks, such as [PR triage](./scheduled-tasks/pr-triage.md) and the hourly [weekly credit pacer](./scheduled-tasks/weekly-credit-pacer.md)
- [Resources](./resources.md) - Every live resource is claimed, and a renamed or removed one is retired and deleted safely
- [Rust](./rust.md) - Rust coding standards
- [Security](./security.md) - Security rules and the checks that enforce them (secret scanning, ignored secret files, Dependabot coverage)
- [CI speed](./ci.md) - CI under 10 minutes and never over 30 (CI-1xx), which tests run where (CI-2xx), the full suite before every deploy (CI-3xx) and the coverage ratchet (COV-002)
- [Testing](./testing.md) - Testing standards and requirements
- [Toolchain](./toolchain.md) - Toolchain management and requirements
- [Tech radar](./tech-radar.md) - Every approved, evaluated and held technology and vendor, with exemplar projects
- [TypeScript](./typescript.md) - TypeScript coding standards
- [Websites](./web.md) - Search (SEO), AI agent readiness and web performance rules (WEB-1xx to WEB-4xx) for every site we deploy, checked by Lighthouse CI and `chores site-check`

---

# Languages

All code in this repository must be written in Rust unless there is a specific exception.

Exceptions:
- TypeScript (for vscode extensions only)
- Kotlin and Android's XML (only the one activity and the resources an
  Android app must have, as in `sparkhill/blue_eel/android`)
- Configuration files (TOML, YAML, JSON, etc.)
- Documentation (Markdown, etc.)

Python is never an exception (Jim, 2026-11-29). The audit fails a new
`.py` file (QUAL-408), and the ones left to port are in
`standards/python-files.toml`. Shell scripts are being ported into `chores`
(QUAL-404).

No shell scripts (bash, sh, etc.) should be used. All scripting and automation must be done in Rust.

For detailed Rust coding standards, see [rust.md](./rust.md).

# Testing

For unit: Rust normal testing (cargo test)
For integration: TBD (Leaning toward appium)

# Benchmarking

For profiling: samply
For reporting/regression: criterion

# Cross compilation

Always use: cross

# Error Handling

For applications: [anyhow](https://docs.rs/anyhow/latest/anyhow/index.html).  
For libraries: [thiserror](https://docs.rs/thiserror/latest/thiserror/index.html).

For future consideration: [RFC 9457](https://www.rfc-editor.org/rfc/rfc9457.html)

# Logging

Always use: tracing

# Parallelism

For compute-bound: Rayon.  
For IO-bound: async/await (tokio runtime)

# Gaming

For engine: Bevy

# Web applications

For framework: Dioxus
For http: Axum
For OpenAPI: Utopia
For reverse proxy: Pingora

# CIAM

Always use: Auth0

# Databases

For general purpose: committed files first, then committed SQLite read with rusqlite, then Cloudflare D1 when a deployed service must write at runtime ([decision 0004](./decisions/0004-database-engine.md)). SurrealDB is on hold (see the [tech radar](./tech-radar.md)).
For realtime stateful sync: SpacetimeDB

# CLIs

For traditional: Clap.  
For TUIs: Ratatui

# Math

For linear algebra: nalgebra
For matrices/arrays: ndarray
