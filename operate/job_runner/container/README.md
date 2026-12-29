# operate/job_runner/container

`job-runner`, the job runner Container's one program, and its
[Dockerfile](Dockerfile): static binaries (`job-runner`, and the
tools its steps run: `evals`, the sites' live tests, `zizmor` and OpenTofu) on distroless `static`, run as uid 65532, with no shell and no git binary
([container image standard](../../../standards/docs/containers.md)).

- `job-runner serve [--listen <addr:port>]` answers `POST /run` for the
  Worker's `Runner` Durable Object (port 8080), plus the health routes.
- `job-runner run <https source> <sha or main> [step]` runs one step once
  and prints its log, for trying the image by hand.

The checkout ([src/checkout.rs](src/checkout.rs)) is a shallow fetch of one
commit with gitoxide over rustls on aws-lc-rs (post-quantum key exchange
first). What the Worker does with the answer is in [../README.md](../README.md).
