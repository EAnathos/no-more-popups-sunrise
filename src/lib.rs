//! No More Pop-ups: hides selected client toasts, chat lines and prompts.
//!
//! The mod is client-only. Each feature is a toggle on its page in
//! Options > Mods, and every default matches the original mod.

mod config;

use mod_api::text::TextContent;
use mod_api::{
    self, ClientChatReceivedEvent, ClientHost, Flow, Hooks, Registrar, RegistrationContext,
    ScreenOpening, ScreenOpeningEvent, ScreenTarget, Text, ToastAddEvent, ToastKind,
};

#[derive(Default)]
struct Mod;

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    /// Register the settings the mods screen shows.
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        for setting in config::settings() {
            let _ = r.register_setting(setting);
        }
    }

    /// Skip the multiplayer warning and the narrator onboarding prompt.
    ///
    /// The original mod flips vanilla's `skipMultiplayerWarning` and
    /// `onboardAccessibility` options. Those options are not exposed here, so
    /// the requested screen is replaced by the one the prompt would lead to.
    fn screen_opening(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenOpeningEvent<'_>,
    ) -> Option<ScreenOpening> {
        screen_override(
            event.new.id,
            host.setting_bool(config::MULTIPLAYER_WARNING)
                .unwrap_or(true),
            host.setting_bool(config::NARRATOR).unwrap_or(true),
        )
    }

    /// Drop a toast before it enters the queue when its family is hidden.
    fn toast_add(&self, host: &dyn ClientHost, event: &mut ToastAddEvent<'_>) -> Flow {
        // The original checks FastQuit before the generic system toggle, so
        // the compatibility setting overrides "Hide system toasts".
        if event.kind == ToastKind::System
            && host.setting_bool(config::FASTQUIT).unwrap_or(false)
            && is_fastquit_toast(&plain_text(event.title, &|_| None))
        {
            return Flow::Cancel;
        }

        let Some((key, default)) = config::toast_setting(event.kind) else {
            return Flow::Continue;
        };
        if host.setting_bool(key).unwrap_or(default) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    /// Hide advancement and modded datapack chat lines.
    fn client_chat_received(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientChatReceivedEvent<'_>,
    ) -> Flow {
        if host
            .setting_bool(config::ADVANCEMENT_MESSAGES)
            .unwrap_or(false)
            && is_advancement_chat(event.message)
        {
            return Flow::Cancel;
        }

        if event.system {
            let plain = plain_text(event.message, &|key| host.translate(key));
            let nether_weather = host.setting_bool(config::NETHER_WEATHER).unwrap_or(false);
            let terralith = host.setting_bool(config::TERRALITH).unwrap_or(false);
            if hides_modded_message(&plain, nether_weather, terralith) {
                return Flow::Cancel;
            }
        }

        Flow::Continue
    }
}

/// The replacement screen for a prompt, or `None` to let it open.
///
/// Both the underscore ids the pinned client reports and the hyphenated names
/// that appear elsewhere in the same binary are matched, so a future rename
/// does not silently disable the feature.
fn screen_override(
    id: &str,
    skip_multiplayer_warning: bool,
    skip_onboarding: bool,
) -> Option<ScreenOpening> {
    match id {
        "multiplayer_warning" | "multiplayer-warning" if skip_multiplayer_warning => {
            Some(ScreenOpening::Vanilla(ScreenTarget::Multiplayer))
        }
        "onboarding" | "accessibility-onboarding" if skip_onboarding => {
            Some(ScreenOpening::Vanilla(ScreenTarget::Title))
        }
        _ => None,
    }
}

/// Whether a decorated chat line is an advancement notice.
///
/// Vanilla and NeoForge servers send these as `chat.type.advancement.*`
/// translations, so the key is enough and no language-dependent text match is
/// needed.
fn is_advancement_chat(message: &Text) -> bool {
    matches!(
        &message.content,
        TextContent::Translatable { key, .. } if key.starts_with("chat.type.advancement")
    )
}

/// Whether a system line was printed by a supported datapack or mod.
fn hides_modded_message(plain: &str, nether_weather: bool, terralith: bool) -> bool {
    (nether_weather
        && plain.contains("Nether Weather")
        && plain.contains("was successfully loaded"))
        || (terralith
            && plain.contains("Hello, thank you for downloading ")
            && plain.contains("Terralith"))
}

/// Whether a system toast is FastQuit's save confirmation.
fn is_fastquit_toast(plain: &str) -> bool {
    plain.to_ascii_lowercase().contains("fastquit")
}

/// Flatten a component tree to the characters the game would show.
///
/// `translate` resolves a translation key with the selected language; pass a
/// closure returning `None` when only literal text is available.
fn plain_text(text: &Text, translate: &dyn Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    append_plain(text, translate, &mut out);
    out
}

fn append_plain(text: &Text, translate: &dyn Fn(&str) -> Option<String>, out: &mut String) {
    match &text.content {
        TextContent::Literal(value) => out.push_str(value),
        TextContent::Translatable {
            key,
            fallback,
            arguments,
        } => {
            match translate(key) {
                Some(resolved) => out.push_str(&resolved),
                None => {
                    if let Some(fallback) = fallback {
                        out.push_str(fallback);
                    } else {
                        out.push_str(key);
                    }
                }
            }
            for argument in arguments {
                append_plain(argument, translate, out);
            }
        }
        TextContent::Keybind(key) => out.push_str(key),
        _ => {}
    }
    for child in &text.children {
        append_plain(child, translate, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::{ScreenOpening, ScreenTarget, Text};

    #[test]
    fn detects_advancement_chat_messages() {
        assert!(is_advancement_chat(&Text::translate(
            "chat.type.advancement.task",
            Vec::new()
        )));
    }

    #[test]
    fn ignores_other_chat_messages() {
        assert!(!is_advancement_chat(&Text::literal("Alex joined the game")));
    }

    #[test]
    fn redirects_the_multiplayer_warning_to_the_server_list() {
        assert_eq!(
            screen_override("multiplayer_warning", true, true),
            Some(ScreenOpening::Vanilla(ScreenTarget::Multiplayer))
        );
        assert_eq!(
            screen_override("multiplayer-warning", true, true),
            Some(ScreenOpening::Vanilla(ScreenTarget::Multiplayer))
        );
    }

    #[test]
    fn redirects_narrator_onboarding_to_the_title() {
        assert_eq!(
            screen_override("onboarding", true, true),
            Some(ScreenOpening::Vanilla(ScreenTarget::Title))
        );
        assert_eq!(
            screen_override("accessibility-onboarding", true, true),
            Some(ScreenOpening::Vanilla(ScreenTarget::Title))
        );
    }

    #[test]
    fn leaves_prompts_alone_when_their_toggle_is_off() {
        assert_eq!(screen_override("multiplayer_warning", false, true), None);
        assert_eq!(screen_override("onboarding", true, false), None);
        assert_eq!(screen_override("world_select", true, true), None);
    }

    #[test]
    fn matches_supported_modded_messages() {
        assert!(hides_modded_message(
            "Nether Weather was successfully loaded.",
            true,
            false
        ));
        assert!(hides_modded_message(
            "Hello, thank you for downloading Terralith!",
            false,
            true
        ));
        assert!(!hides_modded_message(
            "Nether Weather was successfully loaded.",
            false,
            false
        ));
        assert!(!hides_modded_message("Terralith", true, false));
    }

    #[test]
    fn matches_fastquit_toasts_regardless_of_case() {
        assert!(is_fastquit_toast("FastQuit"));
        assert!(is_fastquit_toast("Saved and quit - FastQuit"));
        assert!(!is_fastquit_toast("Saved and quit"));
    }

    #[test]
    fn flattens_literals_translations_arguments_and_children() {
        let translated = Text::translate("toast.fastquit", vec![Text::literal(" now ")])
            .append(Text::literal("done"));
        assert_eq!(
            plain_text(&translated, &|key| (key == "toast.fastquit")
                .then(|| "FastQuit".to_string())),
            "FastQuit now done"
        );
        assert_eq!(
            plain_text(&translated, &|_| None),
            "toast.fastquit now done"
        );
    }
}
