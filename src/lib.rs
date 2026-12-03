//! No More Pop-ups: hides selected client toasts and advancement chat lines.
//!
//! The mod is client-only. Each feature is a toggle on its page in
//! Options > Mods, and every default matches the original mod.

mod config;

use mod_api::text::TextContent;
use mod_api::{
    self, ClientChatReceivedEvent, ClientHost, Flow, Hooks, Registrar, RegistrationContext, Text,
    ToastAddEvent,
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

    /// Drop a toast before it enters the queue when its family is hidden.
    fn toast_add(&self, host: &dyn ClientHost, event: &mut ToastAddEvent<'_>) -> Flow {
        let Some((key, default)) = config::toast_setting(event.kind) else {
            return Flow::Continue;
        };
        if host.setting_bool(key).unwrap_or(default) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    /// Hide the chat lines the server adds when an advancement is completed.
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
            Flow::Cancel
        } else {
            Flow::Continue
        }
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

#[cfg(test)]
mod tests {
    use super::is_advancement_chat;
    use mod_api::Text;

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
}
