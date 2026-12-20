# Clear a Safe Browsing flag or manual action on one of our domains

- **Kind:** on demand (when Chrome, a Search Console or Bing email, or the
  search job says one of our hosts is flagged, or a manual action arrives)
- **Status:** open whenever a flag is live; first used 2026-12-20 for
  `jimhillr.com` (thread "Investigate pane phishing warning")
- **Time:** about 15 minutes for Jim, after the fix has landed; Google's
  review then takes from a day to a few weeks
- **Cost:** $0

## What it's for

A Safe Browsing flag makes Chrome, Firefox and Safari show a red
"deceptive site" or "dangerous site" page in front of every host on the
flagged domain, products included (WEB-504 in [web.md](../web.md)). A
manual action drops pages or the whole site from Google's results. Both
stay until the cause is fixed **and** Google reviews it.

## Why a person

Search Console and Bing Webmaster Tools have no API for security issues,
manual actions or review requests. Only a property owner can see the
flagged URLs and ask for a review (WEB-502), and that owner is Jim. An
agent finds the cause and lands the fix; Jim reads the report and sends
the request.

## Before you start

- Signed in to [Search Console](https://search.google.com/search-console)
  as an owner of the domain property, and for Bing to
  [Bing Webmaster Tools](https://www.bing.com/webmasters).
- An operate incident is open for the flag (operate decision 0001).

## Steps

1. In Search Console, pick the **domain** property (for example
   `jimhillr.com`, not a single host), then **Security & Manual Actions →
   Security issues**. Copy every URL and issue type it lists into the
   incident thread. Then open **Manual actions** and do the same.
2. An agent finds why each URL was flagged and fixes it by PR: for a
   deceptive-page flag, usually a page that looks like a sign-in for
   another site or sends visitors straight to one (WEB-505, security rule
   11). Wait until the fix is deployed and the agent confirms the flagged
   URL no longer shows the pattern.
3. Back in **Security issues**, choose **Request review**. In the box,
   say what was wrong and what changed, in plain words, for example:
   "pane.jimhillr.com sent visitors straight to our own Cloudflare Access
   sign-in on another domain. It now shows its own page with a Sign in
   button and never redirects automatically (fix: <link to PR>)."
   Send it once. Don't send it again for at least a week: repeated
   requests can slow the review.
4. For a manual action, use **Request review** on that report with the
   same kind of note.
5. In Bing Webmaster Tools, check **Security** (or the site's Overview)
   for the same flag; if present, use its review request the same way.
6. If you believe the flag was wrong and nothing changed, report it at
   [Safe Browsing's error form](https://safebrowsing.google.com/safebrowsing/report_error/)
   instead, with the same note.

## Where secrets go

None. The task uses Jim's own sign-in and makes no credential.

## Verify

- Search Console's Security issues page says "No issues detected", and
  Google's email says the review passed.
- [Google's site status page](https://transparencyreport.google.com/safe-browsing/search)
  for the domain says "No unsafe content found" (check by hand; the job
  never calls this page).
- The search job's next reputation run is green and pane's scorecard
  shows it. Tell the incident thread "done" so it closes the incident.

## Undo or rotate

None: a review request can't be withdrawn. If the review fails, Google
says why; fix that and start again at step 2.
