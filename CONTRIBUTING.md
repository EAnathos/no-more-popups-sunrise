# Contributing to No More Popups

Thanks for helping build No More Popups.

## Before opening an issue

- Search existing issues and pull requests for the same report or proposal.
- Use the issue forms for bugs and feature requests.
- For work beyond a small fix, describe the user problem and proposed behavior before implementation.
- For bug reports, include the Sunrise build, mod version or commit, client/server context, reproduction steps and relevant logs. Do not attach full worlds or private files.

## Development setup

Install Rust and Sunrise's `cargo sunrise-mod` tool. Builds must use the Sunrise version pinned in `sunrise-mod.toml` and the SDK fetched by the tool into `.sunrise/`.

```sh
cargo sunrise-mod check
cargo sunrise-mod build
cargo test
```

The README describes player-facing behavior. See [the development guide](docs/development.md) for in-game verification and [the architecture notes](docs/architecture.md) for implementation decisions.

## Branch workflow

- `main` is the long-lived branch containing reviewed changes and releases.
- Create short-lived topic branches from the latest `main`, then open a pull request back to `main`.
- Use descriptive prefixes: `feature/`, `fix/`, `docs/`, `refactor/`, `test/` or `chore/`.
- Do not commit directly to `main`, force-push shared branches or delete shared branches.
- Keep pull requests focused. Update the README when player-facing behavior changes and `docs/architecture.md` when technical decisions change.

<!-- Villagefolk-style projects may add `dev` as the integration branch: topic branches from `dev`, PRs back to `dev`, reviewed merges into `main` for release. State it here if used. -->

## Commit messages

Use a concise Conventional Commit subject:

```text
<type>(optional-scope): <imperative summary>
```

Common types: `feat`, `fix`, `docs`, `refactor`, `test`, `chore`, `build` and `ci`. Write subjects in English, use one logical change per commit and omit the trailing period. Never commit generated build output or `.sunrise/` SDK files.

## Architecture guidelines

- Keep behavior and timing logic in plain Rust functions; unit-test it with `cargo test`.
- Keep Sunrise event and host calls at the edges of `src/lib.rs`.
- Use only supported public Sunrise mod APIs; record limitations in `docs/architecture.md`.
- Store user preferences in Sunrise settings; keep animation and detection state transient.
- Handle disconnect, world change and unload as explicit reset paths.
- Avoid server hooks, networking and mandatory dependencies unless a feature requires them.

<!-- For a port, add: reimplement original behavior with Sunrise hooks and APIs rather than translating Java calls one-to-one; preserve the original license notice. -->

## Pull requests

Explain the user-visible change, implementation approach and API assumptions. Include linked issues, check/build results and in-game verification steps. A reviewer should be able to tell what changed and how to verify it.

## Release process

Prepare releases from a clean, up-to-date `main` with Sunrise's release tooling once the mod is functional and registry-ready. Verify version, icon, page, metadata and in-game behavior. The first public version is `0.1.0`; hold `1.0.0` until the required checks are resolved. Do not hand-edit generated release assets or signing data.

## License

By contributing, you agree that your work can be distributed under this repository's [PolyForm Noncommercial License 1.0.0](LICENSE). Only submit material you have the right to contribute.
