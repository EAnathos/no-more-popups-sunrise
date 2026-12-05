# Release checklist

- [ ] Changes are reviewed and merged to `main` from a topic branch.
- [ ] Sunrise build and supported game version are correct in `sunrise-mod.toml`.
- [ ] `cargo sunrise-mod check` and `cargo sunrise-mod build` succeed.
- [ ] `cargo test` passes.
- [ ] EAnathos has tested and validated the in-game checks in [the development guide](development.md), including all reset paths, or explicitly asked the agent to test.
- [ ] The four documented API limitations in the README and architecture notes still hold for the pinned build.
- [ ] Confirm client/server installation behavior as documented in the README.
- [ ] Repository registered with the Sunrise registry and its pull request merged.
- [ ] Update version and release notes through Sunrise's release tooling.
- [ ] `icon.png` is the original project's MIT-licensed icon (400×400, under 256 KiB), and the MIT notice is preserved in [LICENSE](../LICENSE).
- [x] Add at least one real in-game screenshot under `page/gallery/` and enable the `[[screenshots]]` entry in `page.toml`.
- [ ] Verify repository description, registry metadata and README links.
- [ ] Confirm the published package contains no local SDK or build artifacts.

The first public version is `0.1.0`. Hold `1.0.0` until the tracked issues and
required in-game checks are resolved.
