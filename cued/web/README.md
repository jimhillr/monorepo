# cued/web

Cued in the browser: a Dioxus app on the
[design system](../../design_system/README.md), phone first. It shows what
[the Worker](../worker/README.md) answers and sends what you tap; it decides
nothing itself.

| Page | Address |
| --- | --- |
| Watchlist, with search | `/` |
| Up next | `/up-next` |
| Watched | `/watched` |
| Partner | `/partner` |
| An invite link; the secret is after `#`, so no server sees it | `/invite#<secret>` |
| Account | `/account` |
| One title | `/titles/show-<n>`, `/titles/film-<n>` |
| Help, asking for help and feedback | `/help`, from [the user guide](../docs/user/README.md) |
| One question and its answers | `/support/<id>#<secret>` |
| What people asked, for Cued's owner | `/inbox` |
| Privacy | `/privacy`, from [privacy.toml](../docs/privacy.toml) |

- **Signing in** happens only when someone presses Sign in. The token stays
  in memory, so a reload asks again.
- **The agreement** is the first page after signing in, until the person agrees
  to its newest version. Account opens without it.
- **No pictures from a title source.** A poster loaded from TVmaze would tell
  it who looked at what (CUED-009).
- **Security headers** are in [`public/_headers`](public/_headers); its
  policy and the one in `src/main.rs` are kept in step by a test. No inline
  styles.

See [CONTRIBUTING.md](CONTRIBUTING.md) to work on it.
