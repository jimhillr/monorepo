# me requirements

What Jim Hill's site promises its visitors. The format and the rules are in
[standards/docs/evals.md](../../standards/docs/evals.md); the evals that
check each requirement are in [evals.toml](../evals.toml).

Drafted by an agent on 2026-12-07 from the Netlify site it replaces
(captured from jimhillr.com that day) and Jim's ask to rebuild it here.

## ME-001: The home page says who Jim is

- Priority: must
- Why: The site exists so people can learn who Jim is, what he cares about
  and what he builds.
- Accept: `/` shows Jim's name, the tagline "Be better, build better." and
  three rows of cards (My Passion, My Projects, My Hobbies), each card with
  its image, title and text, all in the HTML with JavaScript off. My
  Projects shows the six most complete product-plane apps, each with its
  favicon, stage and tagline, read from their `docs/public.toml` (Jim,
  2026-12-08).

## ME-002: The resume is one click away

- Priority: must
- Why: The resume is what most visitors come for.
- Accept: every page links to `/resume`, which shows the summary, the
  experience as an engineer, educator and entrepreneur, the education and
  the skills from `content/resume.md`, and prints cleanly.

## ME-003: The site meets the web standard

- Priority: must
- Why: Jim's rule that every site we deploy is found, readable by agents
  and fast (standards/docs/web.md).
- Accept: each page has a unique title and description, a canonical URL,
  Open Graph tags and JSON-LD; `robots.txt` (with the AI crawler stance),
  `sitemap.xml`, `llms.txt` and a Markdown copy of each page are served;
  an unknown path answers the 404 page; no JavaScript ships.

## ME-004: Every deploy says what it is and that it is healthy

- Priority: must
- Why: Deploy decision 0002 and the `/version.json` rule in AGENTS.md.
- Accept: `/livez`, `/readyz` and `/startupz` answer `ok`, `/healthz`
  answers a `pass` report, and `/infoz` and `/version.json` name the
  deployed commit.

## ME-005: The site never exposes Jim's private details or links to GitHub

- Priority: must
- Why: User trust and privacy come first (AGENTS.md), and applications
  never link to GitHub (Jim, 2026-12-05).
- Accept: no page or Markdown copy contains an email address, a phone
  number or a link to github.com, and the CSP allows no script.

## ME-006: The site answers at me.jimhillr.com

- Priority: should
- Why: Jim's site moves off Netlify to its own address on the jimhillr.com
  zone (infra decision 0001; Jim, 2026-12-12: me and app "can point to our
  new 'me' project").
- Accept: `https://me.jimhillr.com` serves the site with a valid
  certificate, `app.jimhillr.com` answers a 301 to the same path on it, and
  every page served from `jimhillr-me.pages.dev` names `me.jimhillr.com` as
  its canonical URL.
