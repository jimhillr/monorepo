---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

Add `chores containers` for the IMG rules ([containers.md](../docs/containers.md), [decision 0050](../docs/decisions/0050-container-images.md)) before or with the first image (Bear Down odds compute, phase 1 of its [plan, PR 1727](https://github.com/jimhillr/monorepo/pull/1727)). `--check` in the audit reads every `Dockerfile`: the last stage starts FROM an approved base (IMG-001), every FROM has a tag and an `@sha256:` digest (IMG-002), the last stage has only `COPY --from=`, `USER 65532:65532` and `ENTRYPOINT`/`CMD`/`EXPOSE`/`LABEL` (IMG-003, IMG-005), a `.dockerignore` keeps out `target/`, `.env*` and `.git` (IMG-006), and the directory has a `docker` entry in `.github/dependabot.yml` (extend SEC-006). `run` builds each changed image in PR CI and weekly: verifies the base signature with cosign, builds with `--sbom=true --provenance=true`, runs the binary with `--read-only --user 65532 -- --version`, scans the image for secrets and known CVEs (pick the scanner on the tech radar, open source, no account), checks the SBOM packages against `licenses.toml`, and reports the compressed size against IMG-009. After the odds plan row lands in the vendor register, add a row for container bases (distroless, Chainguard static, scratch).
