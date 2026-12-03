# Architecture notes

## Scope and decisions

- Mod id: `no_more_poppus`. Mod side: `client`.
- Pinned Sunrise build: `94256510f74e6843754e0a93fd9e4da7e45b1056` (see `sunrise-mod.toml`).
- <!-- Record the activation model, settings surface, dependencies and what the mod deliberately does not do. -->

<!-- For a port, add: the original project and license, what it relied on (mixins, Java libraries), what was replaced by Sunrise hooks/APIs, and what remains different. -->

## Verified SDK behavior

<!-- Record only what was checked against the pinned SDK. Look hooks up with `cargo sunrise-mod hooks <words>`; do not guess names or fields. -->

- 

## Component boundaries

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | Hook registration and the thin Sunrise-facing edge. |
| <!-- `src/<module>.rs` --> | <!-- Pure logic that can be tested without the game. --> |
| `assets/no_more_poppus/lang/en_us.json` | Settings labels, tooltips and keybind names. |

Keep behavior logic independent from Sunrise events where practical. Avoid private game internals; add server hooks or networking only when the feature needs them.

## Known checks before release

- 
