# Architecture notes

## Scope and decisions

- Mod id: `no_more_popups`. Mod side: `client`.
- Pinned Sunrise build: `94256510f74e6843754e0a93fd9e4da7e45b1056` (see
  `sunrise-mod.toml`).
- Client-only: no server hooks, no networking and no mandatory dependencies.
- Settings use Sunrise's mod settings (`Registrar::register_setting` and
  `ClientHost::setting_bool`), so the game draws and persists them on the mod's
  page in Options > Mods.
- Defaults match the original No More Pop-ups mod: recipe, tutorial and
  advancement toasts are hidden, narrator onboarding and the multiplayer
  warning are skipped, while system toasts and advancement chat messages stay
  visible until the player opts in. The modded compatibility toggles are off.

## Original project and port

This is a port of [No More Pop-ups](https://github.com/Alfakynz/No-More-Popups)
by Alfakynz, licensed MIT. The original is a Java mod built on mixins. This
port reimplements the behavior with Sunrise hooks instead of translating Java
calls one-to-one.

### Feature mapping

General features:

| Original mechanism | Sunrise port | Status |
| --- | --- | --- |
| `ToastManagerMixin` cancels recipe, tutorial and advancement toasts | `Hooks::toast_add` and `ToastKind` | Ported |
| `ToastManagerMixin` cancels system toasts | `Hooks::toast_add` with `ToastKind::System` | Ported |
| `AdvancementMixin` cancels `chat.type.advancement.*` system chat lines | `Hooks::client_chat_received` and `TextContent::Translatable` | Ported |
| `OptionsMixin` sets `skipMultiplayerWarning` | `Hooks::screen_opening` redirects `multiplayer_warning` to `ScreenTarget::Multiplayer` | Ported differently |
| `OptionsMixin` sets `onboardAccessibility` and `AccessibilityMixin` closes the onboarding screen | `Hooks::screen_opening` redirects `onboarding` to `ScreenTarget::Title` | Ported differently |
| `ExperimentalMixin` / `ExperimentalWorldMixin` suppress the experimental world warning | No matching hook or screen id | Not possible with the pinned API |
| `ResourcePackMixin` forces `PackCompatibility.isCompatible()` | No client pack-compatibility hook | Not possible with the pinned API |
| `ConfigSettings` / `ModConfig` JSON file and Cloth Config screen | `Hooks::register`, `SettingSpec` and `ClientHost::setting_bool` | Ported |

Modded compatibility features:

| Original mechanism | Sunrise port | Status |
| --- | --- | --- |
| `ModdedToastMixin` matches FastQuit's system toast title | `toast_add` matches `"FastQuit"` in the title | Ported |
| `ModdedMessageServerMixin` matches Nether Weather's load line | `client_chat_received` matches the system line text | Ported |
| `ModdedMessageServerMixin` matches Terralith's load line | `client_chat_received` matches the system line text | Ported |
| `ModdedMessageClientMixin` intercepts Chunks Fade In's `LocalPlayer.displayClientMessage` lines | No hook exposes lines the client adds itself | Not possible with the pinned API |
| `ModdedToastMixin` matches the `net.frozenblock.lib` toast class | `toast_add` does not expose the toast class | Not possible with the pinned API |

The multiplayer and narrator features cannot write vanilla's options file.
`ScreenOpening::Cancel` only keeps the current screen, which would strand the
player, so both prompts are answered with `ScreenOpening::Vanilla`: the warning
opens the server list and onboarding opens the title screen. The replacement
does not fire `screen_opening` a second time, so there is no loop.

The original's `ModdedToastMixin` checks FastQuit before the generic system
toggle. The port keeps that precedence: when "Hide FastQuit toasts" is on, the
FastQuit toast is dropped even if "Hide system toasts" is off.

### Why some features cannot be ported

- **Experimental world warning.** The original changes the boolean passed to
  `WorldOpenFlows.confirmWorldCreation` and makes
  `PrimaryLevelData.worldGenSettingsLifecycle` return `Lifecycle.stable()`.
  Sunrise exposes neither call. The confirmation is a generic confirm screen
  with no dedicated `ScreenView.id`, and `ScreenView` carries no widget or
  message text, so the warning cannot be told apart from other confirmations.
  [Tracked upstream](https://github.com/sunrise-org/sunrise/issues/8085).
- **Resource pack compatibility warning.** The original overrides
  `PackCompatibility.isCompatible()`. Sunrise's closest hook,
  `resource_pack_status`, reports a client's answer to the server after a pack
  was offered; it does not expose or change local pack compatibility.
  [Tracked upstream](https://github.com/sunrise-org/sunrise/issues/8086).
- **Chunks Fade In messages.** The original intercepts
  `LocalPlayer.displayClientMessage`, which covers lines the client adds
  itself. `client_chat_received` explicitly does not receive those lines, and
  no other hook exposes local chat or action-bar text. Matching server chat
  instead would swallow unrelated messages while the original's flag is set.
  [Tracked upstream](https://github.com/sunrise-org/sunrise/issues/8087).
- **FrozenLib toasts.** The original matches the toast class name
  `net.frozenblock.lib...`. `ToastAddEvent` exposes only `kind`, `title` and
  `description`; matching titles would hide unrelated toasts.
  [Tracked upstream](https://github.com/sunrise-org/sunrise/issues/8088).

The modded compatibility toggles target the text these mods and datapacks
print, not a class name. They keep working if a Sunrise port prints the same
text, but they do not load or emulate the original NeoForge mods.

## Verified SDK behavior

Checked against the pinned SDK with `cargo sunrise-mod hooks` and the generated
API sources:

- `toast_add` runs before a candidate enters the queue and before slot
  allocation, animation or sound. Returning `Flow::Cancel` drops only that
  candidate. `ToastKind` distinguishes `Advancement`, `Recipe`, `Tutorial`,
  `System` and `Other`. Recipe and system toasts that update in place do not
  fire another add event.
- `client_chat_received` receives the decorated line as an owned `Text` tree.
  Translation keys are retained in `TextContent::Translatable`, so advancement
  messages can be detected without matching localized text. The hook is not
  told about lines the client adds itself.
- `SettingSpec::toggle` registers a boolean setting, and
  `ClientHost::setting_bool` reads the player's value or its default. Settings
  are available in the title screen's config phase, so `screen_opening` can
  read them while deciding which title screen to open.
- `screen_opening` exposes `ScreenView.id`, including the title screens
  `multiplayer_warning` and `onboarding`. Both underscore ids and the
  hyphenated spellings found in the same client binary are matched defensively.
- `Hooks::register` runs once at startup and is the only place settings can be
  registered.

## Component boundaries

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | Sunrise hook registration, screen redirection, chat and toast filtering. |
| `src/config.rs` | Setting keys, defaults and the pure toast-family mapping. |
| `assets/no_more_popups/lang/en_us.json` | English setting labels and tooltips. |
| `assets/no_more_popups/lang/fr_fr.json` | French setting labels and tooltips. |

Keep behavior logic in plain functions where practical. Do not reach into
private game internals; add server hooks or networking only when a feature
genuinely needs them.

## Known checks before release

- Validate every toggle in-game, including persistence across a restart and the
  reset paths after disconnect, world change and unload.
- The four documented API limitations are intentional differences from the
  original, not unfinished work.
