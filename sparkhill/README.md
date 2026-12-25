# sparkhill

Sparkhill groups the Sparkhill website and the Blue Eel letter tracing app,
each with the project that deploys it to Cloudflare Pages. The folder itself
holds no code, only the shared decisions and issues.

Why it's named: Sparkhill is Spark Hill, the reading tutoring that the
website tells families about and that Blue Eel's practice supports.

| Project | Does |
| --- | --- |
| [`website/`](website/README.md) | The Sparkhill website, a static Perseus export. |
| [`cloudflare/`](cloudflare/README.md) | Deploys the website to <https://sparkhill.jimhillr.com>. |
| [`blue_eel/`](blue_eel/README.md) | Blue Eel, a Dioxus app for letter and word tracing practice. |
| [`tracing/`](tracing/README.md) | Blue Eel's letters and tracing checks, with no user interface, used by the app. |
| [`blue_eel_cloudflare/`](blue_eel_cloudflare/README.md) | Builds Blue Eel's release: the bundle with its headers, route pages, sitemap and `llms.txt`. |
| [`blue_eel_manage_worker/`](blue_eel_manage_worker/README.md) | Serves Blue Eel at <https://blue-eel.jimhillr.com>, and its API Worker: checks every `/api` call from the learners', guardians' and experts' pages in Blue Eel. |
| [`blue_eel_bevy/`](blue_eel_bevy/README.md) | An experiment: Blue Eel's practice screen drawn with Bevy, for the domain experts to compare with the canvas. |

How to use Blue Eel and the website is in the
[user guide](docs/user/README.md). Decisions are in
[docs/decisions](docs/decisions/README.md), plans in
[docs/plans](docs/plans/), the roadmap in
[docs/roadmap.md](docs/roadmap.md) and open work in
[issues/](issues/). How to build and test each project is in
[CONTRIBUTING.md](CONTRIBUTING.md).
