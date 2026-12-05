# Development guide

This guide covers local development for No More Pop-ups (Sunrise port).
Player-facing behavior is described in the [README](../README.md).

## Requirements

- Rust and Cargo
- Sunrise's `cargo sunrise-mod` tool

The target Sunrise build is pinned in `sunrise-mod.toml`. The first check
fetches the matching SDK into the ignored `.sunrise/` directory.

## Build and check

From the repository root:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo sunrise-mod check
cargo sunrise-mod build
```

The build writes the mod package to `target/sunrise-mod/no_more_popups.smod`.
Commit `Cargo.lock` for a native mod.

## In-game verification

Create the dedicated test instance at
`/home/eanathos/.local/share/sunrise/game/instances/no-more-popups-sunrise/`
(or another clear instance name) with only this mod inside:

```sh
cargo sunrise-mod build
INSTANCE=/home/eanathos/.local/share/sunrise/game/instances/no-more-popups-sunrise
mkdir -p "$INSTANCE/sunrise-native-mods"
cp target/sunrise-mod/no_more_popups.smod "$INSTANCE/sunrise-native-mods/no_more_popups.smod"
printf 'mod.no_more_popups:true\n' > "$INSTANCE/sunrise-mods.txt"
```

EAnathos launches that instance from the Sunrise launcher, tests the mod and
takes the screenshots. Unless the request explicitly asks for in-game testing,
the agent must not launch the game, take screenshots or claim in-game
validation; it should refresh the instance and ask EAnathos to test. After each
rebuild, copy the fresh `.smod` into the same instance and state exactly what to
check. Keep the instance single-mod so screenshots and behavior checks are not
polluted by other mods.

### Default behavior

1. Unlock a new recipe: no "New Recipe Unlocked!" toast appears.
2. Complete an advancement: no advancement toast appears, but the advancement
   chat message still appears (the chat toggle is off by default).
3. Trigger a tutorial hint: no tutorial toast appears.
4. Trigger a system notice (for example a backup or narrator status): the
   system toast still appears, because system toasts are off by default.
5. Play music: the now-playing toast still appears.
6. Click **Multiplayer** on the title screen: the server list opens without the
   multiplayer safety warning.
7. Launch the game with a fresh options file (or delete the onboarding flag):
   the narrator onboarding screen does not appear; the title screen opens
   instead.

### Toggles

8. Open Options > Mods > No More Pop-ups. Turn "Hide recipe toasts" off and
   unlock a recipe: the toast appears again.
9. Repeat for advancement and tutorial toasts.
10. Turn "Hide system toasts" on and trigger a system notice: it is hidden.
11. Turn "Hide advancement chat messages" on and complete an advancement: the
    chat line is hidden.
12. Turn "Skip the multiplayer warning" off and click **Multiplayer**: the
    warning appears again.
13. Turn "Skip narrator onboarding" off and relaunch from a fresh options file:
    the onboarding screen appears again.
14. Turn the mod off in Options > Mods and confirm vanilla pop-ups and prompts
    return.
15. Restart the game and confirm every toggle kept its value.

### Modded compatibility

These checks need the matching datapack or a mod that prints the same line.
They can be skipped if the instance has no such source, but the toggles must
still render and persist.

16. With "Hide Nether Weather messages" on, load a world using Nether Weather:
    its "was successfully loaded" chat line is hidden. With the toggle off, the
    line appears.
17. With "Hide Terralith messages" on, load a world using Terralith: its
    "Hello, thank you for downloading Terralith" line is hidden. With the
    toggle off, the line appears.
18. With "Hide FastQuit toasts" on, quit through FastQuit: its save toast is
    hidden even if "Hide system toasts" is off. With both toggles off, the toast
    appears.

Record the Sunrise build and selected settings when reporting a behavior
issue. To run directly, use
`cargo sunrise-mod run --resources <prepared-resources> -- --world <world>`
with resources prepared from the user's own Java Edition install.

## Screenshot

The repository includes an in-game screenshot at
`page/gallery/no_more_popups-in-game.png` showing the mod's settings page. It is
enabled by the `[[screenshots]]` entry in `page.toml`. Replace it when the
settings UI changes; the current screenshot predates the new toggles and should
be refreshed after the in-game check.

## Project map

```text
assets/no_more_popups/lang/  Setting labels and tooltips
docs/architecture.md         Sunrise API findings and implementation decisions
src/lib.rs                   Sunrise hooks, screen redirection and text matching
src/config.rs                Setting keys, defaults and pure logic
```

See [CONTRIBUTING.md](../CONTRIBUTING.md) for branch, commit and pull request
conventions.
