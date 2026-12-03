# Contributing to No More Pop-ups (Sunrise port)

Thanks for helping build the Sunrise port of No More Pop-ups.

## Before opening an issue

- Search existing issues and pull requests for the same report or proposal.
- Open an issue for a bug or a feature request, with the details below.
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
- Reimplement original behavior with Sunrise hooks and APIs rather than translating Java mixins one-to-one.
- Preserve the original project's MIT notice for any original code, behavior or asset that is reused.

## Pull requests

Explain the user-visible change, implementation approach and API assumptions. Include linked issues, check/build results and in-game verification steps. A reviewer should be able to tell what changed and how to verify it.

## Release process

Prepare releases from a clean, up-to-date `main` with Sunrise's release tooling once the mod is functional and registry-ready. Verify version, icon, page, metadata and in-game behavior. The first public version is `0.1.0`; hold `1.0.0` until the required checks are resolved. Do not hand-edit generated release assets or signing data.

## License

Sunrise-specific contributions are distributed under this repository's [PolyForm Noncommercial License 1.0.0](LICENSE). The original project and its icon remain under the MIT License, with the notice preserved in [LICENSE](LICENSE). Only submit material you have the right to contribute.
