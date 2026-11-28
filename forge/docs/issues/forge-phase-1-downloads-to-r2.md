# Phase 1: game downloads to R2, with GitHub Releases as a mirror

- Epic: forge
- Phase: 1
- Priority: medium
- Needs: R2 turned on (the human task r2-enable-and-billing-alert)

Jim said yes on 2026-11-28. `nightly-downloads.yml` and `standards/scripts/downloads.sh` publish game binaries to an R2 bucket served under jimhillr.com. Upload to GitHub Releases becomes an optional mirror step, so the downloads still work when any git host is down. Pane's download links read the R2 URLs.
