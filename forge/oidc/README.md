# forge/oidc

How a CI job proves itself to one of our Workers with no shared secret: its
forge signs a short-lived token (OIDC) that says which repository, workflow,
branch and commit the job runs for, and this crate checks it.

```rust
let pin = Pin::github(vec![
    ("repository", "jimhillr/monorepo".into()),
    ("ref", "refs/heads/main".into()),
]);
match forge_oidc::verify(bearer, &[pin], "jimhillr-deploy").await? {
    Ok(job) => job.claim("sha"),
    Err(why) => return refuse(why),
}
```

- The claims are checked first, so a token that would be refused anyway
  never makes the Worker fetch the forge's keys.
- The forge's keys come from the pin the token's issuer names, never from
  the token.
- Only RS256 is accepted, the one algorithm both forges sign with.

[deploy/service](../../deploy/service/README.md) uses it. The gate and the
LFS store still carry their own copies
([to-do](../issues/one-oidc-check.md)).
