//! What happens to one recognized utterance: voice command, or
//! cleanup (+ optional translation) then insertion. Pure logic with
//! the translator injected, so it is unit-tested without network.
//!
//! Developer: surjolive (https://github.com/surjolive)

use crate::settings::Settings;
use crate::launcher::parse_open_app_command;
use crate::text::{cleanup_text, parse_voice_command, TranslateMode, VoiceCommand};
use crate::translator::TranslationResult;

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Insert(String),
    Command(VoiceCommand),
    OpenApp(String),
    Nothing(String), // status message, nothing inserted
}

pub fn process_utterance(
    raw: &str,
    settings: &Settings,
    translate_mode: TranslateMode,
    translate: &dyn Fn(&str, TranslateMode) -> TranslationResult,
) -> Action {
    let raw = raw.trim();
    if raw.is_empty() {
        return Action::Nothing("কিছু শোনা যায়নি, আবার চেষ্টা করুন".to_string());
    }
    if let Some(app) = parse_open_app_command(raw) {
        return Action::OpenApp(app);
    }
    if let Some(command) = parse_voice_command(raw) {
        return Action::Command(command);
    }
    let cleaned = cleanup_text(
        raw,
        settings.spoken_punctuation,
        settings.auto_capitalization,
    );
    if cleaned.is_empty() {
        return Action::Nothing("কিছু শোনা যায়নি, আবার চেষ্টা করুন".to_string());
    }
    if translate_mode == TranslateMode::Off {
        // Plain dictation: exactly what was said, never translated.
        return Action::Insert(cleaned);
    }
    let result = translate(&cleaned, translate_mode);
    let final_text = cleanup_text(
        &result.text,
        settings.spoken_punctuation,
        settings.auto_capitalization,
    );
    if final_text.is_empty() {
        Action::Insert(cleaned)
    } else {
        Action::Insert(final_text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::translator::maybe_translate;

    fn no_translate(text: &str, _mode: TranslateMode) -> TranslationResult {
        TranslationResult {
            text: text.to_string(),
            translated: false,
            source: String::new(),
            target: String::new(),
            error: String::new(),
        }
    }

    #[test]
    fn plain_dictation_not_translated() {
        let s = Settings::default();
        assert_eq!(
            process_utterance("আমি ভালো আছি", &s, TranslateMode::Off, &maybe_translate),
            Action::Insert("আমি ভালো আছি".to_string())
        );
    }

    #[test]
    fn command_and_empty() {
        let s = Settings::default();
        assert_eq!(
            process_utterance("মুছে ফেলো", &s, TranslateMode::Off, &no_translate),
            Action::Command(VoiceCommand::DeleteLast)
        );
        assert!(matches!(
            process_utterance("  ", &s, TranslateMode::Off, &no_translate),
            Action::Nothing(_)
        ));
    }

    #[test]
    fn open_app_action() {
        let s = Settings::default();
        assert_eq!(
            process_utterance("YouTube খোলো", &s, TranslateMode::Off, &no_translate),
            Action::OpenApp("youtube".to_string())
        );
        assert_eq!(
            process_utterance("open Chrome", &s, TranslateMode::Off, &no_translate),
            Action::OpenApp("chrome".to_string())
        );
    }

    #[test]
    fn translator_mode_uses_injected_translator() {
        let s = Settings::default();
        let fake = |_text: &str, _mode: TranslateMode| TranslationResult {
            text: "I am fine".to_string(),
            translated: true,
            source: "bn".to_string(),
            target: "en".to_string(),
            error: String::new(),
        };
        assert_eq!(
            process_utterance("আমি ভালো", &s, TranslateMode::BnToEn, &fake),
            Action::Insert("I am fine".to_string())
        );
    }
}
