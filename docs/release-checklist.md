# Release checklist

- [ ] Changes are reviewed and merged to `main` from a topic branch.
- [ ] Sunrise build and supported game version are correct in `sunrise-mod.toml`.
- [ ] `cargo sunrise-mod check` and `cargo sunrise-mod build` succeed.
- [ ] `cargo test` passes.
- [ ] EAnathos has tested and validated the in-game checks in [the development guide](development.md), including all reset paths, or explicitly asked the agent to test.
- [ ] Confirm client/server installation behavior as documented in the README.
- [ ] Repository registered with the Sunrise registry and its pull request merged.
- [ ] Update version and release notes through Sunrise's release tooling.
- [ ] Icon is a square PNG, at most 512×512 and 256 KiB, generated in a Minecraft / pixel-art style (not copied from the original mod).
- [ ] Verify repository description, registry metadata and README links.
- [ ] Confirm the published package contains no local SDK or build artifacts.

The first public version is `0.1.0`. Hold `1.0.0` until the tracked issues and required in-game checks are resolved.
