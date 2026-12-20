---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-20
---

Clear Google Safe Browsing's flag on `jimhillr.com`. On 2026-12-20 Chrome showed Jim a phishing warning on `pane.jimhillr.com`, and Google's [site status](https://transparencyreport.google.com/safe-browsing/search?url=jimhillr.com) listed `jimhillr.com` as "some pages unsafe" (last checked Dec 14). Every subdomain checked on its own (pane, www, account, secrets, blue-eel, bear-down, sparkhill, sponsor) showed clean, and pane's Access sign-in worked. Jim verified the domain in Search Console the same day (TXT record in IaC since #1784), but the report was still pending.

Jim, 2026-12-20: "Lets wait until next credit cycle to review Google results." So start after the weekly credit reset (Friday 2026-12-26 05:00 UTC). Then follow [the runbook](../docs/runbooks/search-reputation-flag.md): Jim copies the URLs from Search Console's Security issues page, an agent fixes what it names (likely suspect: Access-guarded hosts that send visitors straight to a sign-in page on `cloudflareaccess.com`, WEB-505), and Jim requests the review. $0; about 1 session plus Jim's 15 minutes.
