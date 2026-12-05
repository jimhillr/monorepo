---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-05
---

Blue Eel's web app has no lockfile: `sparkhill/webapp/.gitignore` lists `Cargo.lock`, and the crate is not in a workspace, so every deploy resolves its 188 crates afresh and ships whatever versions crates.io serves that hour. Nothing audits them: the nightly dependency audit (SEC-003, `deps-check.sh --all`) reads only tracked lockfiles, `.github/dependabot.yml` has an npm entry for `/sparkhill/webapp` but no cargo one, and SEC-006 can't notice because it starts from tracked lockfiles too. A compromised or broken release of any transitive crate would reach children's devices on the next deploy with no review. Remove `Cargo.lock` from the `.gitignore`, commit the lockfile (today's resolution is clean: `cargo audit` found no advisories on 2026-12-05), add the cargo Dependabot entry, and build with `--locked`. `blueeel/` ignores its lockfile the same way; fix it before it deploys. Found by the [risk audit](../../docs/audits/2026-12-05-blueeel-risk.md#1-the-live-app-is-built-from-unlocked-dependencies).
