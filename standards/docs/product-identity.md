# Product identity

Each product writes down who it is once, in `<project>/docs/product.toml`:
its name, its address, its mail and its look. Everything that shows or uses
one of these reads it from there at build time, so moving a product to
another address is a change to one file
([decision 0055](decisions/0055-each-product-stands-on-its-own.md) item 2).

Jim, 2026-12-24: "A good thought experiment would be, 'what would it take
to move blue-eel.jimhillr.com to app.blue-eel.com for example. It should be
a pretty easy move.'"

## The file

```toml
name = "Blue Eel"
site_host = "blue-eel.jimhillr.com"
api_host = "api.blue-eel.jimhillr.com"
mail_domain = "jimhillr.com"
theme = "blueeel"
operator_line = "Blue Eel is made by jimhillr."

[addresses]
privacy = "privacy@jimhillr.com"
security = "security@jimhillr.com"

[sender]
name = "Blue Eel"
address = "blue-eel@jimhillr.com"
```

| Field | Required | What it is |
| --- | --- | --- |
| `name` | yes | The name people see |
| `site_host` | yes | The host the site is served on, with no scheme or path |
| `api_host` | no | The host of the product's API Worker; leave it out when there is none |
| `mail_domain` | yes | The domain the product's mail is sent from and received on |
| `theme` | yes | The product's `design_system` theme id |
| `operator_line` | yes | The one line that names who runs the product |
| `addresses.privacy`, `addresses.security` | yes | Where people write about privacy, and about a security hole |
| `addresses.help` | no | Where people ask for help by mail; leave it out when help is a page in the product |
| `sender.name`, `sender.address` | no | Who the product's mail comes from; leave `[sender]` out when it sends none |

Rules for the values:

- **Write what is true today.** An address goes in only once mail to it is
  answered, because pages show it to people.
- An address in `[addresses]` is on the product's `mail_domain` or, until
  the product has its own, on `jimhillr.com`. The sender is always on
  `mail_domain`.
- A field the format doesn't have is an error, so a typo can't pass.
- No secrets, and nothing a user shouldn't see: every value is public.

It is a separate file from `docs/project.toml` because that one decides who
may approve a change. Changing `docs/product.toml` moves nothing by itself:
hosts, mail rules and sign-in addresses still change through `infra`, with
its own review.

## Reading it

Rust code reads the file with `Product::parse` from
[`jimhillr_model`](../../jimhillr/model/README.md), from a build script or
a test, never at runtime. `site_origin()` and `api_origin()` give the
`https://` forms. A file that can't read it while building (`_headers`,
`wrangler.toml`, `index.html`) is either generated from it or held equal to
it by a test in the project.

`jimhillr_model` is in the dev plane. Reading it at build time keeps to
[planes](planes.md) rule 4, which is about calls at runtime; a product that
moves out copies the one source file.

## The check

`chores isolation` checks it, in `mise run //:audit`:

| Rule | Warns when |
| --- | --- |
| ISO-006 | A product people use (`plane = "product"`, phase `preview`, `live` or `promoted`) has no `docs/product.toml`. |
| ISO-007 | The file doesn't read, or `docs/api.toml` or `docs/public.toml` gives the product another host. |
| ISO-008 | One of the product's own files writes out its site or API host, or an address on `jimhillr.com` or its mail domain, on more lines than its baseline allows. |
| ISO-009 | The baseline allows more lines than a file still has. |

The scan reads the project's tracked code and config files, comments
included, and leaves out docs, issues and tests (`tests/`, `e2e/`,
`tests.rs`, `*_tests.rs`, `*.spec.ts` and a Rust file's own test module).

`<project>/docs/identity-baseline.toml` lists the files that still write
the identity out, and how many lines do. It only shrinks. After moving
lines to `docs/product.toml`, run:

```bash
cargo run --quiet --manifest-path chores/Cargo.toml -- isolation --update-identity <project>
```

The command writes a project's first baseline as it finds it. After that it
only lowers counts, and deletes the file when nothing is left.

The findings are warnings until every product has its file
([to-do](../issues/product-identity-file.md)).

## Adding a product's file

1. Write `docs/product.toml` with what is true today.
2. Run `chores isolation --update-identity <project>` and commit the
   baseline it writes.
3. Move the listed lines over in later PRs, a few files at a time.
