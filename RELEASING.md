# Releasing

A release is needed when the API changes (`openapi.json`) or the client itself does, not with every release of the site.

1. Take the live API description and rewrite `src/types.rs`:

   ```bash
   curl -fsSL -o openapi.json https://filmstills.io/docs/api/openapi.json
   FILMSTILLS_GENERATE=1 cargo test --test openapi
   cargo test
   ```

   Tests fail until new methods and parameters are added to `src/client.rs` and to `tests/client.rs`.
2. Raise `version` in `Cargo.toml` and describe the change in `CHANGELOG.md` (a test checks there is an entry).
3. Merge to `main`, then push the tag: `git tag v0.1.1 && git push origin v0.1.1`.

GitHub Actions runs the tests and publishes to crates.io. There is no token: crates.io trusts the workflow `publish.yml` in the environment `release` ([trusted publishing](https://crates.io/docs/trusted-publishing)). docs.rs builds the documentation by itself within minutes.

The workflow "API changes" compares the client with the live API every Monday and fails when they differ.

## The first version

crates.io can only trust a workflow for a crate that exists, so 0.1.0 is published by hand, by an owner of the crate:

```bash
cargo login        # a token from https://crates.io/settings/tokens with the scope publish-new
cargo publish
```

Then on crates.io, the crate's Settings → Trusted Publishing → Add: GitHub, owner `filmstills`, repository `filmstills-rust`, workflow `publish.yml`, environment `release`. Delete the token afterwards.
