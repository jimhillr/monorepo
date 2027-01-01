# Cued

Cued is a watchlist app, still being built, for two people who watch
together. Each keeps their own list of movies and shows and their own
record of what they watched, shares both with one partner, and gets an Up
next section worked out only from what they have already watched.

Jim, 2026-12-17: "Anytime I hear of a new movie or book I want to add it
to a watchlist that my wife and I can share. The other can approve it as
a save for us content and then I won't watch in my own. We can also store
things we have watched so we know which seasons we still need to watch."
On 2026-12-30 he answered an interview that turned this into
[the MVP plan](docs/plans/2026-12-mvp.md).

The app is being built and nobody can reach it yet. On a local build, two
people can each keep a list, record what they watched, see Up next, share as
partners, and download or delete everything. This folder holds:

- [`core/`](core/): the rules as a Rust crate with no network or storage: Up
  next, progress, partners, suggestions and together-only
- [`catalog/`](catalog/): finds movies and shows, from TVmaze and Wikidata
- [`wire/`](wire/): what the app and the Worker say to each other
- [`worker/`](worker/README.md): the server, with Cued's own database
- [`web/`](web/README.md): the app in the browser
- [Mission](docs/mission.md) and [roadmap](docs/roadmap.md)
- [The MVP plan](docs/plans/2026-12-mvp.md): what the first release does
  and the phases that build it
- [Decisions](docs/decisions/)
- [Watchlist](watchlist/): the first titles, as files, starting with
  pirate shows and the James Bond films (Jim, 2026-12-18); test data for
  the build
- [User guide](docs/user/README.md)
- [Issues](issues/README.md): the to-dos of the MVP

"Cued" is the name Jim picked on 2026-12-19; see its [name check](docs/names/cued.md)
and the [free apps that already exist](docs/prior-art.md).

See [CONTRIBUTING.md](CONTRIBUTING.md) to work on it.
