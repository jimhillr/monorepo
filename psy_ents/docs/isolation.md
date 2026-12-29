# psy_ents: isolation

How The Psy-Ents would work outside this repository, and what it shares
with other projects ([project isolation](../../standards/docs/project-isolation.md)).

## Moving out

A copy of this folder needs:

1. **Tasks.** `mise.toml`, `cli/mise.toml` and `site/mise.toml` include
   files from `../standards/tasks/`. Copy those, and
   `standards/scripts/free-tiers.sh` and `evals.sh`, which they call.
2. **Workflows.** One that runs `mise run ci` on pull requests, and
   `mise run release` then `mise run deploy` in `site/` on `main`.
3. **Secrets.** `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`.
4. **Pictures and PDFs.** They are Git LFS files: run `git lfs fetch --all`
   and push them to the new host's LFS. With the packs checked out,
   `mise run release` builds the whole site and `deploy:data`, which reads
   this repository's LFS store ([decision 0003](decisions/0003-website-and-flip-book.md)),
   has nothing to fetch and can go.
5. **Evals.** `evals.toml` needs the `evals` CLI.

One card on Jim's personal site reads `docs/public.toml`. Nothing else in
this repo depends on psy_ents.

## Shared resources

### Cloudflare account (`cloudflare-account`)

#### Why it is shared

Every project's sites run in one free Cloudflare account, so there is one
deploy token to rotate and one set of budgets to guard. psy_ents uses one
Pages project, named in `site/wrangler.toml`.

#### Migration guide

1. Create a free Cloudflare account for the new owner.
2. Create an API token with Cloudflare Pages:Edit for that account only.
3. Deploy; the first `wrangler pages deploy` creates the project.

### jimhillr.com zone (`jimhillr-com-zone`)

#### Why it is shared

Every project starts at `<name>.jimhillr.com`, so one zone holds the hosts.
`infra`'s cloudflare stack ([zones.rs](../../infra/src/stacks/zones.rs))
owns it: `psy-ents.jimhillr.com` is the site's custom domain.

#### Migration guide

1. Add the new address as the Pages project's custom domain.
2. Change `SITE_URL` in `site/src/lib.rs`, `DEPLOY_URL` in `site/mise.toml`,
   `docs/product.toml` and `docs/public.toml`, and deploy.
3. Ask `infra` to turn `psy-ents.jimhillr.com` into a permanent redirect.
