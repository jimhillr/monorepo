---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

AR-06 in the [adversarial review](../../docs/reviews/2026-12-12-adversarial-review/deck.md). Players download the macOS zip and Android APK from the `controlled_chaos-nightly` release, whose assets are replaced in place and can be replaced by any token with `contents: write`; there is no checksum or signature a player can check, and the [user guide](../docs/user/README.md) and README tell players to click Open Anyway, run `xattr -dr com.apple.quarantine` and allow unknown apps. Remove the quarantine instructions now. Then either notarize the macOS build and sign the APK in a job the build code can't read ([deploy issue](../../deploy/issues/deploy-token-reaches-project-build-code.md)), or take the native downloads off the public guide and point players at the web build until we can. Notarizing needs an Apple Developer account ($99 a year): ask Jim with each option's cost before choosing. Moving the files to R2 ([forge issue](../../forge/docs/issues/forge-phase-1-downloads-to-r2.md)) does not make them verifiable.
