# Contributing to secret management

## Getting Started

### Install Toolchain

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd secrets/service
mise install
```

### Build and test

```bash
mise run ci
```

### Try it locally

See "Try it locally" in [README.md](README.md). Never put a real key in
`.dev.vars`.
