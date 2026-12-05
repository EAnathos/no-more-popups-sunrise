//! Settings shown on the mod's page in Options > Mods.

use mod_api::{SettingSpec, ToastKind};

pub const ADVANCEMENT_MESSAGES: &str = "advancement_messages";
pub const ADVANCEMENT_TOASTS: &str = "advancement_toasts";
pub const MULTIPLAYER_WARNING: &str = "multiplayer_warning";
pub const NARRATOR: &str = "narrator";
pub const RECIPE_TOASTS: &str = "recipe_toasts";
pub const SYSTEM_TOASTS: &str = "system_toasts";
pub const TUTORIAL_TOASTS: &str = "tutorial_toasts";
pub const FASTQUIT: &str = "fastquit";
pub const NETHER_WEATHER: &str = "nether_weather";
pub const TERRALITH: &str = "terralith";

/// The settings this mod registers, in the order the mods screen shows them.
///
/// Defaults match the original No More Pop-ups mod: recipe, tutorial and
/// advancement toasts are hidden, narrator onboarding and the multiplayer
/// warning are skipped, while system toasts and advancement chat messages stay
/// visible until the player opts in. Modded compatibility toggles are off.
pub fn settings() -> [SettingSpec; 10] {
    [
        SettingSpec::toggle(
            ADVANCEMENT_MESSAGES,
            "no_more_popups.setting.advancement_messages",
            false,
        )
        .tooltip("no_more_popups.setting.advancement_messages.tooltip"),
        SettingSpec::toggle(
            ADVANCEMENT_TOASTS,
            "no_more_popups.setting.advancement_toasts",
            true,
        )
        .tooltip("no_more_popups.setting.advancement_toasts.tooltip"),
        SettingSpec::toggle(
            MULTIPLAYER_WARNING,
            "no_more_popups.setting.multiplayer_warning",
            true,
        )
        .tooltip("no_more_popups.setting.multiplayer_warning.tooltip"),
        SettingSpec::toggle(NARRATOR, "no_more_popups.setting.narrator", true)
            .tooltip("no_more_popups.setting.narrator.tooltip"),
        SettingSpec::toggle(RECIPE_TOASTS, "no_more_popups.setting.recipe_toasts", true)
            .tooltip("no_more_popups.setting.recipe_toasts.tooltip"),
        SettingSpec::toggle(SYSTEM_TOASTS, "no_more_popups.setting.system_toasts", false)
            .tooltip("no_more_popups.setting.system_toasts.tooltip"),
        SettingSpec::toggle(
            TUTORIAL_TOASTS,
            "no_more_popups.setting.tutorial_toasts",
            true,
        )
        .tooltip("no_more_popups.setting.tutorial_toasts.tooltip"),
        SettingSpec::toggle(FASTQUIT, "no_more_popups.setting.fastquit", false)
            .tooltip("no_more_popups.setting.fastquit.tooltip"),
        SettingSpec::toggle(
            NETHER_WEATHER,
            "no_more_popups.setting.nether_weather",
            false,
        )
        .tooltip("no_more_popups.setting.nether_weather.tooltip"),
        SettingSpec::toggle(TERRALITH, "no_more_popups.setting.terralith", false)
            .tooltip("no_more_popups.setting.terralith.tooltip"),
    ]
}

/// The setting that controls `kind` and its default, or `None` for toasts this
/// mod leaves alone.
pub fn toast_setting(kind: ToastKind) -> Option<(&'static str, bool)> {
    match kind {
        ToastKind::Advancement => Some((ADVANCEMENT_TOASTS, true)),
        ToastKind::Recipe => Some((RECIPE_TOASTS, true)),
        ToastKind::System => Some((SYSTEM_TOASTS, false)),
        ToastKind::Tutorial => Some((TUTORIAL_TOASTS, true)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::SettingKind;

    fn default_of(key: &str) -> bool {
        settings()
            .into_iter()
            .find(|setting| setting.key == key)
            .map(|setting| match setting.kind {
                SettingKind::Toggle { default } => default,
                _ => panic!("{key} is not a toggle"),
            })
            .unwrap_or_else(|| panic!("{key} is not registered"))
    }

    #[test]
    fn maps_the_supported_toast_families_and_defaults() {
        assert_eq!(
            toast_setting(ToastKind::Advancement),
            Some((ADVANCEMENT_TOASTS, true))
        );
        assert_eq!(
            toast_setting(ToastKind::Recipe),
            Some((RECIPE_TOASTS, true))
        );
        assert_eq!(
            toast_setting(ToastKind::System),
            Some((SYSTEM_TOASTS, false))
        );
        assert_eq!(
            toast_setting(ToastKind::Tutorial),
            Some((TUTORIAL_TOASTS, true))
        );
    }

    #[test]
    fn leaves_other_toasts_alone() {
        assert_eq!(toast_setting(ToastKind::Other), None);
    }

    #[test]
    fn registers_every_toggle_with_the_original_default() {
        assert_eq!(settings().len(), 10);
        assert!(!default_of(ADVANCEMENT_MESSAGES));
        assert!(default_of(ADVANCEMENT_TOASTS));
        assert!(default_of(MULTIPLAYER_WARNING));
        assert!(default_of(NARRATOR));
        assert!(default_of(RECIPE_TOASTS));
        assert!(!default_of(SYSTEM_TOASTS));
        assert!(default_of(TUTORIAL_TOASTS));
        assert!(!default_of(FASTQUIT));
        assert!(!default_of(NETHER_WEATHER));
        assert!(!default_of(TERRALITH));
    }
}
