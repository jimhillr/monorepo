# Planes and kinds

Every project is described by two labels (Jim, 2026-11-28). Its **plane**
says who it serves and who depends on it. Its **kind** says what sort of
thing it is. They replace the "tiers" of decision 0019
(`software-development-platform`, `technical-platform`, `product`) and the
word "platform", which is no longer used on its own.

## Planes

| Plane | Who it serves | Was |
| --- | --- | --- |
| **Dev plane** | Us: how we build, check, deploy and guard software, and the rules agents follow. Strict review. | `software-development-platform` |
| **Shared plane** | Many products: what they reuse. Libraries first; a service only for a good engineering reason. | `technical-platform` |
| **Product plane** | End users: each product, run as its own company. | `product` |

Every project is in exactly one plane.

## Kinds

| Kind | What it is | Example |
| --- | --- | --- |
| **App** | A UI a person opens: a web or mobile app | the cookbook web UI (product plane) |
| **Service** | Something running: a Worker API, a Durable Object, a scheduled job | the feedback Worker (shared plane) |
| **Library** | Code other projects import | `auth_sdk` (shared plane) |
| **Tooling** | Run by hand or by CI | `chores` (dev plane) |

Jim: "change tool to tooling", "let's use app to mean a UI, a service to mean a running service", and app is a kind (2026-11-28). A product's own internal library is a
product-plane library. A project that has parts of more than one kind
lists its main kind; its parts can say their own.

## Rules

Jim, 2026-11-28: "the goal is to minimize the amount of shared-plane
services. We should only ever have a shared-plane service if there are
good engineering reasons such as cost, risk, or performance. We should
have a bias for libraries in the shared-plane and ensure that
product-plane is as independent as possible. Dev-plane services should
never ever be called by shared-plane services or product-plane services."

1. **Keep shared-plane services to a minimum.** Add one only for a good
   engineering reason, such as cost, risk to end users or performance, and
   say which reason in the decision that adds it. Otherwise build a
   library.
2. **Prefer libraries in the shared plane.** Shared code ships as
   something products import and run themselves, not as something they
   call.
3. **Keep the product plane independent.** A product should keep working,
   and be able to move to its own company, without anything another
   product runs (see "Products are separate companies" in `AGENTS.md` and
   [decision 0021](decisions/0021-tenant-scoped-product-data.md)).
4. **Nothing calls into the dev plane.** A shared-plane or product-plane
   service never calls a dev-plane service (pane, the gate, deploy, eval
   or cost services) at runtime. The dev plane may call into the other
   planes, for example to deploy them or check them live.

## Where the labels live

Each project's `docs/project.toml` gets `plane = "dev" | "shared" |
"product"` and `kind = "app" | "service" | "library" | "tooling"`. Until that
lands, decision 0019's tier table and `chores/src/tiers.rs` still use the
old names; see [issues/planes-rename.md](../../issues/planes-rename.md).
A check for rule 4 is in
[issues/planes-dev-plane-call-check.md](../../issues/planes-dev-plane-call-check.md).
