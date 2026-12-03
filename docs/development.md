# Development guide

This guide covers local development for No More Popups. Player-facing behavior is described in the [README](../README.md).

## Requirements

- Rust and Cargo
- Sunrise's `cargo sunrise-mod` tool

The target Sunrise build is pinned in `sunrise-mod.toml`. The first check fetches the matching SDK into the ignored `.sunrise/` directory.

## Build and check

From the repository root:

```sh
cargo sunrise-mod check
cargo sunrise-mod build
cargo test
```

The build writes the mod package to `target/sunrise-mod/no_more_poppus.smod`. Commit `Cargo.lock` for a native mod.

## In-game verification

Create the dedicated test instance early at `/home/eanathos/.local/share/sunrise/game/instances/no-more-popups-sunrise/` (or another clear instance name) with only this mod inside:

```sh
cargo sunrise-mod build
INSTANCE=/home/eanathos/.local/share/sunrise/game/instances/no-more-popups-sunrise
mkdir -p "$INSTANCE/sunrise-native-mods"
cp target/sunrise-mod/no_more_poppus.smod "$INSTANCE/sunrise-native-mods/no_more_poppus.smod"
printf 'mod.no_more_poppus:true\n' > "$INSTANCE/sunrise-mods.txt"
```

EAnathos launches that instance from the Sunrise launcher, tests the mod and takes the screenshots. Unless the request explicitly asks for in-game testing, the agent must not launch the game, take screenshots or claim in-game validation; it should refresh the instance and ask EAnathos to test. After each rebuild, copy the fresh `.smod` into the same instance and state exactly what to check. Keep the instance single-mod so screenshots and behavior checks are not polluted by other mods.

EAnathos checks that:

1. 

Record the Sunrise build and selected settings when reporting a camera, input or behavior issue. To run directly, use `cargo sunrise-mod run --resources <prepared-resources> -- --world <world>` with resources prepared from the user's own Java Edition install.

## Project map

```text
assets/no_more_poppus/lang/  Settings labels, tooltips and keybind names
docs/architecture.md  Sunrise API findings and implementation decisions
src/lib.rs            Sunrise hooks and registration
```

See [CONTRIBUTING.md](../CONTRIBUTING.md) for branch, commit and pull request conventions.
