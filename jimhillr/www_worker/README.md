# www_worker

`jimhillr-www`: the jimhillr site's edge Worker. It serves the site that
[`../www`](../www/README.md) prerenders as Workers static assets, on
<https://www.jimhillr.com> (a Workers route in infra's
[zones.rs](../../infra/src/stacks/zones.rs)), and runs only for the home
page and `/preview`, where it applies the site's edge flags
([standards decision 0018, amendment of 2026-12-12](../../standards/docs/decisions/0018-feature-flags.md#amendment-edge-flags-for-unreleased-features-on-our-sites-jim-2026-12-12)).

## How it works

| Path | Served by | Counts against the free plan |
| --- | --- | --- |
| `/`, `/index.html` | The Worker: the page with each flagged part removed unless the visitor may see it | Yes, 100,000 requests a day |
| `/preview`, `/preview/*` | Cloudflare Access (account members only), then the Worker, which sends the previewer home | Yes |
| Everything else (CSS, icons, agent and status files, the 404 page) | Static assets | No |

The flags are declared in [`src/edge.rs`](src/edge.rs):

| Flag | What it hides | Default |
| --- | --- | --- |
| `sponsor` | Sponsor buttons and links, until the sponsor portal takes live payments | `preview` |

Each flag is `off`, `preview` or `on`. Until pane's flag page lands
([phase 3](../../standards/issues/edge-flags-3-pane-switches.md)) nothing
stores a state, so the code default is the state: the sponsor buttons
show only to Jim, signed in at <https://www.jimhillr.com/preview>. To
release a part, set its flag `on` (its default, until phase 3), and later
delete the flag. The rules, the KV store and the Access check are in the
shared [`auth_sdk/edge_flags`](../../auth_sdk/edge_flags/README.md) crate;
[`src/glue.rs`](src/glue.rs) connects them to the runtime.

The deploy (the shared `cloudflare-worker-assets` tasks) builds the site
with `mise run release` in `../www`, adds `version.json`, looks up the
`/preview` Access application's AUD by `ACCESS_DOMAIN` and sets
`ACCESS_TEAM` and `ACCESS_AUD` on the Worker. Without them nobody is a
previewer.

## Development

```bash
mise run ci        # fmt, clippy (native and wasm32), build, tests
mise run release   # build ../www/dist and the Worker bundle
mise run dev       # wrangler dev, after release
```
