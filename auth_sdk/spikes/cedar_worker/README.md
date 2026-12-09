# Cedar on Workers spike

A throwaway experiment for
[auth_sdk decision 0003](../../docs/decisions/0003-cedar-spike.md): does the
[Cedar](https://github.com/cedar-policy/cedar) policy engine (`cedar-policy`
crate) run inside a Rust Cloudflare Worker, how big and how fast is it, and
can it say what decision 0002 needs? It is never deployed and no app uses
it. Delete this folder when the decision is settled.

## What's here

| Path | What it is |
| --- | --- |
| [`policies/cookbook.cedarschema`](policies/cookbook.cedarschema) | Users, levels, teams, the app, cookbooks owned by a team, recipes in a cookbook |
| [`policies/cookbook.cedar`](policies/cookbook.cedar) | The sealed admin, an appointed curator, team ownership of cookbooks and recipes, and a `forbid` that keeps `appoint` the admin's |
| [`src/lib.rs`](src/lib.rs) | `Engine`: parse and validate the policies once, then `check` with per-request entities; fails closed |
| [`src/worker_glue.rs`](src/worker_glue.rs) | The Worker: `POST /check` with `{principal, action, resource, entities}` |
| [`src/bin/bench.rs`](src/bin/bench.rs) | Cold and warm timings |
| [`tests/cases.rs`](tests/cases.rs) | The cases the decision asks about |

## Run it

```sh
cargo test                                       # the cases, natively
cargo run --release --bin bench                  # native timings
rustup target add wasm32-unknown-unknown wasm32-wasip1
cargo install worker-build --locked
worker-build --release                           # the Worker's wasm
npx wrangler@4 deploy --dry-run --outdir /tmp/x  # the size the free plan sees
npx wrangler@4 dev                               # then POST /check
cargo build --release --bin bench --target wasm32-wasip1
```

Then run the WASI build on V8, the engine Workers use, with Node. Save
this as `/tmp/bench.mjs` (kept out of the repo, which is Rust only) and run
`node /tmp/bench.mjs target/wasm32-wasip1/release/bench.wasm`:

```js
import { readFile } from "node:fs/promises";
import { WASI } from "node:wasi";

const t0 = performance.now();
const mod = await WebAssembly.compile(await readFile(process.argv[2]));
const t1 = performance.now();
const wasi = new WASI({ version: "preview1", args: [], env: {} });
const instance = await WebAssembly.instantiate(mod, wasi.getImportObject());
console.log(`compile_ms=${(t1 - t0).toFixed(1)}`);
wasi.start(instance);
```

The results are in the decision.
