# No More Popups

Removes various Minecraft in-game pop-ups and messages.

## Multiplayer

<!-- State whether this is a client-only install, a server install, or both, and what changes when only one side installs it. Follow the server's rules about client modifications. -->

## Documentation

- [Development guide](docs/development.md)
- [Architecture notes](docs/architecture.md)
- [Release checklist](docs/release-checklist.md)
- [Contributing](CONTRIBUTING.md)

## Development

Build with `cargo sunrise-mod check` and `cargo sunrise-mod build`. The package is written to `target/sunrise-mod/no_more_poppus.smod`. The mod is pinned to Sunrise build `94256510f74e6843754e0a93fd9e4da7e45b1056`; the tool fetches its SDK into the ignored `.sunrise/` folder. By default EAnathos tests and validates in-game behavior and takes screenshots; ask before launching the game or claiming in-game verification.

<!-- For a port: link the original project and name its license here, and say why the Sunrise id/repository has a `-sunrise`/`_sunrise` suffix. -->

## License

Sunrise-specific code and documentation: [PolyForm Noncommercial License 1.0.0](LICENSE). Original project notices, if any, are preserved in [LICENSE](LICENSE).
