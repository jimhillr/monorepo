# telemetry/visits

`telemetry_visits`: how a jimhillr web app counts its daily visitors and
visits on its own server, with no cookie, no ID and nothing kept in the
browser. Bear Down counted this way first
([decision 0023](../../bear_down/docs/decisions/0023-count-visitors-without-tracking.md));
Blue Eel uses this library
([decision 0010](../../sparkhill/docs/decisions/0010-count-use-without-tracking.md)).
A shared-plane library, not a service: each product compiles its own copy
and keeps its own endpoint, storage, admin page and privacy page.

| Part | Who uses it | What it does |
| --- | --- | --- |
| `page` | the web app | Whether a page load, or coming back to the page, starts a visit |
| `count` (a feature) | the product's Worker | Who isn't counted, the day's count, and what is kept when the day ends |

What is kept:

- **While a UTC day lasts:** how many visits there were, and a sketch
  (HyperLogLog, 2 KB) that says how many different visitors there were
  within about 2% and can't list them. A visitor is an address and a
  browser, hashed with a random salt; neither is stored.
- **When it ends:** two numbers, visitors and visits. The sketch and its
  salt are deleted, so one day can't be matched to another.
- **A month** is therefore a range: at least the busiest day's visitors,
  at most every day's added up.

Do Not Track, Global Privacy Control and crawlers are not counted. The
product also drops test traffic (`feedback_worker::is_synthetic`).
