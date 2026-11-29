# reliability user guide

## Who it's for

Jim, and anyone designing or reviewing something that depends on an outside vendor or holds data.

## Getting started

There is nothing to install. Read the two sets of rules: [vendor redundancy](../vendor-redundancy.md) and [uptime, failure domains and recovery](../uptime.md). The [register](../vendors.md) lists every vendor dependency and the state of its three seats.

## How to

### See what depends on one vendor

Open the [register](../vendors.md). A row whose SaaS B seat isn't `ready` or `on` depends on one vendor today.

### Add a vendor dependency

In the plan or decision that adds it, fill in a register row: the owning domain, the reliability class, the port, the shape, and all three seats with a price now, at 5x and at 100x. A new vendor still needs Jim's sign-off.

### Turn a seat on or off

Not built yet. It will be a switch on pane's Vendors page for the dev and shared planes, and in a product's management app for that product, with `chores vendors set` as the way in when pane is down. Until then a seat changes through a normal change in the owning project.

### Find out how long something may be down

Its reliability class says: class A about 43 minutes a month, class B about 3.6 hours, class C no target. The classes are in [uptime.md](../uptime.md).

### Know what to do when a vendor fails

Follow operate's incident process. The recovery table in [uptime.md](../uptime.md) says what covers each loss today and what will once the seats exist.

## Getting help

Open an issue in [reliability/docs/issues](../issues), or ask Claude in the project chat.
