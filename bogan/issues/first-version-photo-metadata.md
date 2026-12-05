---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Bogan first version / Phase 1: schema and listings"
order: 25
added: 2026-11-29
---

Strip photo metadata before a listing photo is committed, and fail `mise run ci` in `bogan/core` when any file in `bogan/listings/` carries EXIF, XMP or IPTC data (GPS position, camera serial, owner name, original timestamp). The repo is public and git history keeps everything, so a phone photo of a maker's workshop would publish its exact location for good, beyond the name and town the [product brief](../docs/plans/2026-11-product-brief.md) says Bogan publishes. The brief and `first-version-phase-2-photo-checks.md` resize photos at build time, which is after the commit, so the originals (and their metadata) would sit in history and the 45 MB repo estimate, which assumes resized photos, would not hold. Commit only the stripped, resized photo (at most 1600 px, about 300 KB), done by the agent that writes the listing files, and keep the build check as the guard. Test it with a sample JPEG that has a GPS tag. Found by the small_products actor: [audit report](../docs/audits/2026-11-29-small_products-requirements-reality.md).
