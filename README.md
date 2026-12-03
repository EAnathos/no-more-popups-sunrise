# No More Pop-ups (Sunrise port)

Sunrise port of [No More Pop-ups](https://github.com/Alfakynz/No-More-Popups) by Alfakynz.

Removes selected Minecraft client pop-ups and messages. Every feature is a
toggle on the mod's page in **Options > Mods**; defaults match the original mod.

## Features

| Feature | Default |
| --- | --- |
| Recipe unlocked toasts | Hidden |
| Tutorial toasts | Hidden |
| Advancement toasts | Hidden |
| System toasts (narrator status, backups, pack downloads) | Shown |
| Advancement messages in chat | Shown |

The mod leaves unrelated toasts alone, including now-playing music toasts.

## Status

This is an early Sunrise port. The following original features are not ported
yet:

- Narrator onboarding prompt
- Multiplayer warning
- Experimental world warning
- Resource pack compatibility warning
- Compatibility messages and toasts from other mods

See [the architecture notes](docs/architecture.md) for the hook-by-hook
mapping and the current API limitations.

## Multiplayer

This is a client-only mod. A server does not need it, and installing it on a
server changes nothing. It only changes what your own client displays; follow
the server's rules about client modifications.

## Documentation

- [Development guide](docs/development.md)
- [Architecture notes](docs/architecture.md)
- [Release checklist](docs/release-checklist.md)
- [Contributing](CONTRIBUTING.md)

## Development

Build with `cargo sunrise-mod check` and `cargo sunrise-mod build`. The package
is written to `target/sunrise-mod/no_more_popups.smod`. The mod is pinned to
Sunrise build `94256510f74e6843754e0a93fd9e4da7e45b1056`; the tool fetches its
SDK into the ignored `.sunrise/` folder.

By default EAnathos tests and validates in-game behavior and takes screenshots;
ask before launching the game or claiming in-game verification.

## License

Sunrise-specific code and documentation are licensed under the
[PolyForm Noncommercial License 1.0.0](LICENSE).

The original project's behavior and the mod icon are Copyright (c) 2025
Alfakynz and are licensed under the MIT License. The full MIT notice is
preserved in [LICENSE](LICENSE).
