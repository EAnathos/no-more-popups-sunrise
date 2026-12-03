//! Settings shown on the mod's page in Options > Mods.

use mod_api::{SettingSpec, ToastKind};

pub const ADVANCEMENT_MESSAGES: &str = "advancement_messages";
pub const ADVANCEMENT_TOASTS: &str = "advancement_toasts";
pub const RECIPE_TOASTS: &str = "recipe_toasts";
pub const SYSTEM_TOASTS: &str = "system_toasts";
pub const TUTORIAL_TOASTS: &str = "tutorial_toasts";

/// The settings this mod registers, in the order the mods screen shows them.
///
/// Defaults match the original No More Pop-ups mod: recipe, tutorial and
/// advancement toasts are hidden, while system toasts and advancement chat
/// messages stay visible until the player opts in.
pub fn settings() -> [SettingSpec; 5] {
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
}
