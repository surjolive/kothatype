//! Language modes, voice commands and text cleanup.
//! Ported from the Python app (windows/kothatype/languages.py,
//! translator.py mode logic, text_insert.py) so behaviour matches.
//!
//! Developer: surjolive (https://github.com/surjolive)

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanguageMode {
    Bangla,
    English,
    Hindi,
    Auto,
}

impl LanguageMode {
    pub fn value(self) -> &'static str {
        match self {
            LanguageMode::Bangla => "bn-BD",
            LanguageMode::English => "en-US",
            LanguageMode::Hindi => "hi-IN",
            LanguageMode::Auto => "auto",
        }
    }
    pub fn from_value(v: &str) -> LanguageMode {
        match v {
            "bn-BD" => LanguageMode::Bangla,
            "en-US" => LanguageMode::English,
            "hi-IN" => LanguageMode::Hindi,
            _ => LanguageMode::Auto,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            LanguageMode::Bangla => "বাংলা",
            LanguageMode::English => "English",
            LanguageMode::Hindi => "हिन्दी",
            LanguageMode::Auto => "Auto (বাংলা+English)",
        }
    }
    pub fn next(self) -> LanguageMode {
        match self {
            LanguageMode::Bangla => LanguageMode::English,
            LanguageMode::English => LanguageMode::Hindi,
            LanguageMode::Hindi => LanguageMode::Auto,
            LanguageMode::Auto => LanguageMode::Bangla,
        }
    }
    /// Whisper language hint. AUTO lets whisper detect the language
    /// itself (multilingual model), which handles Bangla/English mixing
    /// better than the Python app's single-locale recognizer could.
    pub fn whisper_language(self) -> Option<&'static str> {
        match self {
            LanguageMode::Bangla => Some("bn"),
            LanguageMode::English => Some("en"),
            LanguageMode::Hindi => Some("hi"),
            LanguageMode::Auto => None,
        }
    }
}

/// Translator is a SEPARATE mode, OFF by default: plain dictation always
/// writes exactly what was said, in the language it was said.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranslateMode {
    Off,
    BnToEn,
    EnToBn,
    Auto,
}

impl TranslateMode {
    pub fn value(self) -> &'static str {
        match self {
            TranslateMode::Off => "off",
            TranslateMode::BnToEn => "bn-en",
            TranslateMode::EnToBn => "en-bn",
            TranslateMode::Auto => "auto",
        }
    }
    pub fn from_value(v: &str) -> TranslateMode {
        match v {
            "bn-en" => TranslateMode::BnToEn,
            "en-bn" => TranslateMode::EnToBn,
            "auto" => TranslateMode::Auto,
            _ => TranslateMode::Off,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            TranslateMode::Off => "🌐 Translator: Off",
            TranslateMode::BnToEn => "🌐 বাংলা → English",
            TranslateMode::EnToBn => "🌐 English → বাংলা",
            TranslateMode::Auto => "🌐 Auto ⇄ (বাংলা/English)",
        }
    }
    pub fn next(self) -> TranslateMode {
        match self {
            TranslateMode::Off => TranslateMode::BnToEn,
            TranslateMode::BnToEn => TranslateMode::EnToBn,
            TranslateMode::EnToBn => TranslateMode::Auto,
            TranslateMode::Auto => TranslateMode::Off,
        }
    }
}

pub fn is_bangla_char(c: char) -> bool {
    ('\u{0980}'..='\u{09FF}').contains(&c)
}

pub fn is_hindi_char(c: char) -> bool {
    ('\u{0900}'..='\u{097F}').contains(&c)
}

/// "bn", "en", "mixed" or "none" based on the characters used.
pub fn detect_script(text: &str) -> &'static str {
    let bn = text.chars().any(is_bangla_char);
    let hi = text.chars().any(is_hindi_char);
    let en = text.chars().any(|c| c.is_ascii_alphabetic());
    match (bn, hi, en) {
        (true, _, true) | (_, true, true) => "mixed",
        (true, _, false) => "bn",
        (false, true, false) => "hi",
        (false, false, true) => "en",
        (false, false, false) => "none",
    }
}

/// (source, target) language codes, or None for no translation.
pub fn resolve_direction(mode: TranslateMode, text: &str) -> Option<(&'static str, &'static str)> {
    match mode {
        TranslateMode::Off => None,
        TranslateMode::BnToEn => Some(("bn", "en")),
        TranslateMode::EnToBn => Some(("en", "bn")),
        TranslateMode::Auto => match detect_script(text) {
            "bn" => Some(("bn", "en")),
            "hi" => Some(("hi", "en")),
            "en" => Some(("en", "bn")),
            "mixed" => {
                let bn = text.chars().filter(|c| is_bangla_char(*c)).count();
                let en = text.chars().filter(|c| c.is_ascii_alphabetic()).count();
                if bn >= en {
                    Some(("bn", "en"))
                } else {
                    Some(("en", "bn"))
                }
            }
            _ => None,
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceCommand {
    DeleteLast,
    CopyLast,
    NewLine,
    NewParagraph,
    TranslateOn,
    TranslateOff,
}

/// If the WHOLE utterance is a command, return it. Anything longer is
/// dictation, so normal sentences are never eaten.
pub fn parse_voice_command(text: &str) -> Option<VoiceCommand> {
    let lowered = text.trim().to_lowercase();
    let cleaned = lowered.trim_end_matches(['.', '!', '?', '।', ',', ' ', '\t', '\n']);
    let cleaned = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(match cleaned.as_str() {
        "delete last" | "delete that" | "undo" | "মুছে ফেলো" | "মুছে দাও" | "मिटाओ" | "हटाओ"
        | "শেষটা মুছো" | "শেষটা মুছে ফেলো" => VoiceCommand::DeleteLast,
        "copy last" | "copy that" | "কপি করো" | "কপি করে দাও" | "कॉपी करो" => VoiceCommand::CopyLast,
        "new line" | "নতুন লাইন" | "नई लाइन" => VoiceCommand::NewLine,
        "new paragraph" | "নতুন প্যারা" | "नया पैराग्राफ" => VoiceCommand::NewParagraph,
        "translate mode on" | "translator on" | "অনুবাদ চালু করো" | "अनुवाद चालू करो"
        | "ট্রান্সলেটর চালু করো" => VoiceCommand::TranslateOn,
        "translate mode off" | "translator off" | "অনুবাদ বন্ধ করো" | "अनुवाद बंद करो"
        | "ট্রান্সলেটর বন্ধ করো" => VoiceCommand::TranslateOff,
        _ => return None,
    })
}

const PUNCT_WORDS: &[(&str, &str)] = &[
    ("question mark", "?"),
    ("exclamation mark", "!"),
    ("full stop", "."),
    ("new line", "\n"),
    ("period", "."),
    ("comma", ","),
    ("প্রশ্নবোধক চিহ্ন", "?"),
    ("প্রশ্নবোধক", "?"),
    ("নতুন লাইন", "\n"),
    ("দাঁড়ি", "।"),
    ("কমা", ","),
    ("प्रश्न चिह्न", "?"),
    ("पूर्णविराम", "।"),
    ("नई लाइन", "\n"),
    ("कॉमा", ","),
];

fn replace_word_bounded(text: &str, word: &str, symbol: &str) -> String {
    // Case-insensitive whole-word replacement for ASCII words; plain
    // substring replacement for Bangla (no \b semantics needed there,
    // matching the Python regexes).
    if word.is_ascii() {
        let lower = text.to_lowercase();
        let mut out = String::new();
        let mut rest = text;
        let mut rest_lower = lower.as_str();
        while let Some(pos) = rest_lower.find(word) {
            let before_ok = pos == 0
                || !rest_lower[..pos].chars().last().unwrap().is_ascii_alphanumeric();
            let after = pos + word.len();
            let after_ok = after >= rest_lower.len()
                || !rest_lower[after..].chars().next().unwrap().is_ascii_alphanumeric();
            if before_ok && after_ok {
                out.push_str(&rest[..pos]);
                out.push_str(symbol);
                rest = &rest[after..];
                rest_lower = &rest_lower[after..];
            } else {
                out.push_str(&rest[..pos + word.len()]);
                rest = &rest[pos + word.len()..];
                rest_lower = &rest_lower[pos + word.len()..];
            }
        }
        out.push_str(rest);
        out
    } else {
        text.replace(word, symbol)
    }
}

pub fn apply_spoken_punctuation(text: &str) -> String {
    let mut out = text.to_string();
    for (word, symbol) in PUNCT_WORDS {
        out = replace_word_bounded(&out, word, symbol);
    }
    out
}

fn collapse_spaces(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last_space = false;
    for c in text.chars() {
        if c == ' ' || c == '\t' {
            if !last_space {
                out.push(' ');
            }
            last_space = true;
        } else {
            out.push(c);
            last_space = false;
        }
    }
    out
}

pub fn normalize_text(text: &str, spoken_punctuation: bool) -> String {
    let mut t = if spoken_punctuation {
        apply_spoken_punctuation(text)
    } else {
        text.to_string()
    };
    t = collapse_spaces(&t);
    // No space before punctuation, no space after newline.
    let mut out = String::with_capacity(t.len());
    for c in t.chars() {
        if matches!(c, ',' | '.' | '!' | '?' | '।') && out.ends_with(' ') {
            out.pop();
        }
        if c == ' ' && out.ends_with('\n') {
            continue;
        }
        out.push(c);
    }
    out.trim().to_string()
}

/// Auto-capitalization + tidy spacing. Never adds punctuation the user
/// did not say. Bangla has no letter case and passes through.
pub fn cleanup_text(text: &str, spoken_punctuation: bool, auto_capitalization: bool) -> String {
    let t = normalize_text(text, spoken_punctuation);
    if t.is_empty() {
        return t;
    }
    let mut out = String::with_capacity(t.len());
    let mut capitalize_next = auto_capitalization;
    let mut prev_was_space_or_start = true;
    let chars: Vec<char> = t.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if auto_capitalization
            && c == 'i'
            && prev_was_space_or_start
            && (i + 1 >= chars.len() || !chars[i + 1].is_ascii_alphanumeric())
        {
            out.push('I');
            prev_was_space_or_start = false;
            capitalize_next = false;
            continue;
        }
        if capitalize_next && c.is_ascii_lowercase() {
            out.push(c.to_ascii_uppercase());
            capitalize_next = false;
            prev_was_space_or_start = false;
            continue;
        }
        out.push(c);
        if matches!(c, '.' | '!' | '?' | '।' | '\n') {
            capitalize_next = auto_capitalization;
        } else if !c.is_whitespace() {
            capitalize_next = false;
        }
        prev_was_space_or_start = c.is_whitespace();
    }
    // Space after punctuation when directly followed by a letter.
    let mut spaced = String::with_capacity(out.len());
    let chars: Vec<char> = out.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        spaced.push(c);
        if matches!(c, ',' | '.' | '!' | '?' | '।') {
            if let Some(&next) = chars.get(i + 1) {
                if next.is_ascii_alphabetic() || is_bangla_char(next) {
                    spaced.push(' ');
                }
            }
        }
    }
    spaced.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_cycle_and_values() {
        assert_eq!(LanguageMode::Bangla.next(), LanguageMode::English);
        assert_eq!(LanguageMode::Auto.next(), LanguageMode::Bangla);
        assert_eq!(LanguageMode::English.next(), LanguageMode::Hindi);
        assert_eq!(LanguageMode::Hindi.whisper_language(), Some("hi"));
        assert_eq!(LanguageMode::from_value("hi-IN"), LanguageMode::Hindi);
        assert_eq!(LanguageMode::from_value("bn-BD"), LanguageMode::Bangla);
        assert_eq!(LanguageMode::from_value("junk"), LanguageMode::Auto);
        assert_eq!(LanguageMode::Auto.whisper_language(), None);
    }

    #[test]
    fn translator_off_by_default_direction() {
        assert_eq!(resolve_direction(TranslateMode::Off, "আমি"), None);
        assert_eq!(resolve_direction(TranslateMode::BnToEn, "x"), Some(("bn", "en")));
        assert_eq!(resolve_direction(TranslateMode::Auto, "আমি ভালো"), Some(("bn", "en")));
        assert_eq!(resolve_direction(TranslateMode::Auto, "hello"), Some(("en", "bn")));
        assert_eq!(resolve_direction(TranslateMode::Auto, "123"), None);
        assert_eq!(TranslateMode::from_value("junk"), TranslateMode::Off);
    }

    #[test]
    fn voice_commands_exact_only() {
        assert_eq!(parse_voice_command("মুছে ফেলো।"), Some(VoiceCommand::DeleteLast));
        assert_eq!(parse_voice_command("Copy last"), Some(VoiceCommand::CopyLast));
        assert_eq!(parse_voice_command("নতুন লাইন"), Some(VoiceCommand::NewLine));
        assert_eq!(parse_voice_command("अनुवाद चालू करो"), Some(VoiceCommand::TranslateOn));
        assert_eq!(parse_voice_command("please copy last line"), None);
        assert_eq!(parse_voice_command("আমি কপি করো বললাম"), None);
    }

    #[test]
    fn spoken_punctuation_and_cleanup() {
        assert_eq!(cleanup_text("hello comma world full stop", true, true), "Hello, world.");
        assert_eq!(cleanup_text("আমি ভালো দাঁড়ি", true, true), "আমি ভালো।");
        assert_eq!(cleanup_text("hello comma", false, true), "Hello comma");
        assert_eq!(cleanup_text("i am fine. are you ok question mark", true, true),
                   "I am fine. Are you ok?");
        assert_eq!(cleanup_text("hello world", true, false), "hello world");
    }

    #[test]
    fn detect_script_cases() {
        assert_eq!(detect_script("আমি"), "bn");
        assert_eq!(detect_script("hi"), "en");
        assert_eq!(detect_script("আমি hi"), "mixed");
        assert_eq!(detect_script("42"), "none");
        assert_eq!(detect_script("मैं ठीक हूँ"), "hi");
    }
}
