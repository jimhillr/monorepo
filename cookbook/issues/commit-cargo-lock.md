---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

Cookbook's `.gitignore` ignores `Cargo.lock`, so the shipped wasm app is built from whatever crate versions resolve on the day of each deploy. No other deployed Rust project does this (every other one commits its lockfile), and it leaves end users exposed three ways: the nightly dependency audit and the hooks never scan cookbook (SEC-003 reads only tracked lockfiles, `standards/scripts/deps-check.sh`), `.github/dependabot.yml` has an npm entry for `/cookbook/web` but no cargo entry, so no advisory ever reaches us, and a compromised or yanked crate release would ship on the next deploy without any change in review. Remove `Cargo.lock` from `cookbook/.gitignore`, commit the lockfile from `cargo generate-lockfile`, add a `cargo` entry for `/cookbook` to `dependabot.yml` (SEC-006 then holds), and make the build and release tasks use `--locked`. Run `deps-check.sh --files` on it and fix or file what it reports. Consider an audit check that fails a project whose `.gitignore` lists `Cargo.lock` while it deploys. Found by the [risk audit 2026-11-29](../docs/audits/2026-11-29-risk-risk.md).
