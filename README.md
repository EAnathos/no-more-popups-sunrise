# No More Pop-ups (Sunrise port)

Sunrise port of [No More Pop-ups](https://github.com/Alfakynz/No-More-Popups) by Alfakynz.

Removes selected Minecraft client pop-ups and messages. Every feature is a
toggle on the mod's page in **Options > Mods**; defaults match the original mod.

## Features

| Toggle | Default |
| --- | --- |
| Hide advancement toasts | On |
| Hide recipe toasts | On |
| Hide tutorial toasts | On |
| Hide system toasts | Off |
| Hide advancement chat messages | Off |
| Skip the multiplayer warning | On |
| Skip narrator onboarding | On |
| Hide FastQuit toasts | Off |
| Hide Nether Weather messages | Off |
| Hide Terralith messages | Off |

The mod leaves unrelated toasts alone, including now-playing music toasts.

## Differences from the original

Four original features cannot be implemented with the Sunrise API this mod is
pinned to. They are documented instead of being half-ported:

- **Experimental world warning.** Sunrise exposes neither
  `WorldOpenFlows.confirmWorldCreation` nor
  `PrimaryLevelData.worldGenSettingsLifecycle`, and the confirmation screen has
  no dedicated id or readable text.
  [Tracked upstream](https://github.com/sunrise-org/sunrise/issues/8085).
- **Resource pack compatibility warning.** No client hook exposes pack
  compatibility; `resource_pack_status` only reports a client's answer to a
  server. [Tracked upstream](https://github.com/sunrise-org/sunrise/issues/8086).
- **Chunks Fade In messages.** The original intercepts
  `LocalPlayer.displayClientMessage`. Sunrise's `client_chat_received` does not
  receive lines the client adds itself, and no other hook exposes local chat or
  action-bar text.
  [Tracked upstream](https://github.com/sunrise-org/sunrise/issues/8087).
- **FrozenLib toasts.** The original matches the toast class name.
  `ToastAddEvent` exposes only the toast kind, title and description.
  [Tracked upstream](https://github.com/sunrise-org/sunrise/issues/8088).

The FastQuit, Nether Weather and Terralith toggles match the text those mods and
datapacks print. They do not load those NeoForge mods; they keep working if a
Sunrise port prints the same text.

See [the architecture notes](docs/architecture.md) for the hook-by-hook
mapping and the exact API reasons.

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
