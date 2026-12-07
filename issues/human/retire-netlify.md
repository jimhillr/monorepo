---
added: 2026-12-07
unblocks: nothing; it removes the last Netlify dependency
runbook: standards/docs/runbooks/retire-netlify.md
---

## Requirement

Once jimhillr.com, www, me and app are served from Cloudflare Pages (the jimhillr.com site epic in profiles/jimhillr/issues/), delete the Netlify site jimhillr (jimhillr.netlify.app), its DNS zone for jimhillr.com, and then the Netlify account if nothing else is on it. Netlify is not an approved vendor (cost/AGENTS.md); this takes it out of the project.

## Why it can't be automated

Deleting a vendor site, zone and account is a deletion in Jim's own Netlify account; IaC never deletes (decision 0007) and agents hold no Netlify credential.

## Runbook

[Retire Netlify](../../standards/docs/runbooks/retire-netlify.md)
