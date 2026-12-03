# Architecture notes

## Scope and decisions

- Mod id: `no_more_popups`. Mod side: `client`.
- Pinned Sunrise build: `94256510f74e6843754e0a93fd9e4da7e45b1056` (see `sunrise-mod.toml`).
- Client-only: no server hooks, no networking and no mandatory dependencies.
- Settings use Sunrise's mod settings (`Registrar::register_setting` and
  `ClientHost::setting_bool`), so the game draws and persists them on the mod's
  page in Options > Mods.
- Defaults match the original No More Pop-ups mod: recipe, tutorial and
  advancement toasts are hidden; system toasts and advancement chat messages
  are shown until the player enables them.

## Original project and port

This is a port of [No More Pop-ups](https://github.com/Alfakynz/No-More-Popups)
by Alfakynz, licensed MIT. The original is a Java mod built on mixins. This
port reimplements the behavior with Sunrise hooks instead of translating Java
calls one-to-one.

### Feature mapping

| Original mechanism | Sunrise port | Status |
| --- | --- | --- |
| `ToastManagerMixin` cancels recipe, tutorial, advancement and system toasts | `Hooks::toast_add` and `ToastKind` | Ported |
| `AdvancementMixin` cancels `chat.type.advancement.*` system chat lines | `Hooks::client_chat_received` and `TextContent::Translatable` | Ported |
| `ConfigSettings` / `ModConfig` JSON file and Cloth Config screen | `Hooks::register`, `SettingSpec` and `ClientHost::setting_bool` | Ported |
| `OptionsMixin` sets `skipMultiplayerWarning` and `onboardAccessibility` | No dedicated option in the pinned API | Not ported |
| `AccessibilityMixin` closes the narrator onboarding screen | `Hooks::screen_opening` can see the `onboarding` screen id | Not ported |
| `ExperimentalMixin` / `ExperimentalWorldMixin` suppress the experimental world warning | No dedicated hook found in the pinned API | Not ported |
| `ResourcePackMixin` forces `PackCompatibility.isCompatible` | No pack-compatibility hook found in the pinned API | Not ported |
| Modded compatibility mixins match another mod's toast or chat text | `toast_add` / `client_chat_received` can match the title or message text | Not ported |

The narrator onboarding and multiplayer warning need more investigation:
`ScreenOpening::Cancel` keeps the current screen, which is not equivalent to
vanilla setting `onboardAccessibility = false` or `skipMultiplayerWarning =
true`. A correct port should not block the player on the previous screen.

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
  messages can be detected without matching localized text.
- `SettingSpec::toggle` registers a boolean setting, and
  `ClientHost::setting_bool` reads the player's value or its default. Settings
  are client-only and available once a world is open.
- `screen_opening` exposes `ScreenView.id`, including the title screens
  `multiplayer_warning` and `onboarding`. Its `Cancel` answer keeps the current
  screen, so it is not a drop-in replacement for the original options writes.
- `Hooks::register` runs once at startup and is the only place settings can be
  registered.

## Component boundaries

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | Sunrise hook registration and the thin client-facing edge. |
| `src/config.rs` | Setting keys, defaults and the pure toast-family mapping. |
| `assets/no_more_popups/lang/en_us.json` | English setting labels and tooltips. |
| `assets/no_more_popups/lang/fr_fr.json` | French setting labels and tooltips. |

Keep behavior logic in plain functions where practical. Do not reach into
private game internals; add server hooks or networking only when a feature
genuinely needs them.

## Known checks before release

- Add a real in-game screenshot under `page/gallery/` and enable the
  `[[screenshots]]` entry in `page.toml`.
- Validate every toggle in-game, including persistence across a restart and the
  reset paths after disconnect, world change and unload.
- Decide whether the missing features above can be implemented with supported
  APIs, or document them as intentional differences from the original.
