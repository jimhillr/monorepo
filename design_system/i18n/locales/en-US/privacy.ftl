### The standard privacy page around the policy text (design_system_privacy).
### The policy itself is Markdown, docs/privacy/policy.md, and is translated
### as a whole page (decision 0002, point 11). These words say what we do
### with someone's data, so a translation must promise exactly the same.

## The page

# The browser tab's title. $app (text): the app's name. Never translated.
ds-privacy-title = Privacy · { $app }
# What a search engine shows under the title.
ds-privacy-description = What { $app } keeps in your browser, what it sends and to whom, and your rights.
# A link to the app's first page.
ds-privacy-back = Back to { $app }

## What the app keeps in the browser

ds-privacy-keeps-nothing = { $app } keeps nothing in your browser.
# Table headings.
ds-privacy-stored-what = What
ds-privacy-stored-where = Where
ds-privacy-stored-why = Why
ds-privacy-stored-how-long = How long
# Whether we ask before storing or sending it: the answer is Yes or No.
ds-privacy-asks-first = Asks first
ds-privacy-yes = Yes
ds-privacy-no = No
# Kinds of browser storage; use the names browsers use in your language.
ds-privacy-kind-local-storage = Local storage
ds-privacy-kind-session-storage = Session storage (cleared when you close the tab)
ds-privacy-kind-cookie = Cookie
# A technology's name.
ds-privacy-kind-indexed-db = IndexedDB
# A program from another service that the page loads.
ds-privacy-kind-script = Script
# $place (text): one of the kinds above. $service (text): the service that
# stores it, such as Cloudflare. Never translated.
ds-privacy-set-by = { $place }, set by { $service }
# $why (text): one or more whole sentences.
ds-privacy-leaves-device = { $why } It is sent to the service that set it.

## What the browser sends

ds-privacy-sends-nothing = { $app } sends nothing about you beyond what any web page request carries.
# Table headings.
ds-privacy-sent-what = What
ds-privacy-sent-to = Sent to
ds-privacy-sent-why = Why
# How long we keep it.
ds-privacy-sent-kept = Kept
# Whether we show it to the public: No, or Only as counts.
ds-privacy-sent-published = Published
ds-privacy-only-as-counts = Only as counts

## Services that help run the app

# Table headings.
ds-privacy-vendor-service = Service
ds-privacy-vendor-role = What it does
ds-privacy-vendor-location = Where it keeps data
