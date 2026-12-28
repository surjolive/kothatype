//! Free Bangla <-> English translation, no API key.
//! Same public translate_a/single endpoint the Python app uses.
//! Needs internet; on any failure the original text is returned so
//! dictation never breaks. Only used when Translator mode is ON.
//!
//! Developer: surjolive (https://github.com/surjolive)

use crate::text::{resolve_direction, TranslateMode};

pub const ENDPOINT: &str = "https://translate.googleapis.com/translate_a/single";

#[derive(Debug, Clone, PartialEq)]
pub struct TranslationResult {
    pub text: String,
    pub translated: bool,
    pub source: String,
    pub target: String,
    pub error: String,
}

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

pub fn build_url(text: &str, source: &str, target: &str) -> String {
    format!(
        "{}?client=gtx&sl={}&tl={}&dt=t&q={}",
        ENDPOINT,
        source,
        target,
        url_encode(text)
    )
}

/// Extract translated text from [[[\"chunk\",\"original\",...],...],...]
pub fn parse_translate_response(payload: &serde_json::Value) -> String {
    let mut out = String::new();
    if let Some(chunks) = payload.get(0).and_then(|v| v.as_array()) {
        for chunk in chunks {
            if let Some(s) = chunk.get(0).and_then(|v| v.as_str()) {
                out.push_str(s);
            }
        }
    }
    out.trim().to_string()
}

pub fn translate_text(text: &str, source: &str, target: &str) -> TranslationResult {
    let text = text.trim();
    let fail = |error: String| TranslationResult {
        text: text.to_string(),
        translated: false,
        source: source.to_string(),
        target: target.to_string(),
        error,
    };
    if text.is_empty() || source == target {
        return fail(String::new());
    }
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(8))
        .build();
    let response = agent
        .get(&build_url(text, source, target))
        .set("User-Agent", "KothaType/1.3")
        .call();
    let payload: serde_json::Value = match response {
        Ok(r) => match r.into_json() {
            Ok(v) => v,
            Err(e) => return fail(e.to_string()),
        },
        Err(e) => return fail(e.to_string()),
    };
    let translated = parse_translate_response(&payload);
    if translated.is_empty() {
        return fail("empty response".to_string());
    }
    TranslationResult {
        text: translated,
        translated: true,
        source: source.to_string(),
        target: target.to_string(),
        error: String::new(),
    }
}

pub fn maybe_translate(text: &str, mode: TranslateMode) -> TranslationResult {
    match resolve_direction(mode, text) {
        None => TranslationResult {
            text: text.to_string(),
            translated: false,
            source: String::new(),
            target: String::new(),
            error: String::new(),
        },
        Some((source, target)) => translate_text(text, source, target),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_response_shape() {
        let payload = serde_json::json!([[["I am fine", "আমি ভালো", null, null, 1]], null, "bn"]);
        assert_eq!(parse_translate_response(&payload), "I am fine");
        assert_eq!(parse_translate_response(&serde_json::json!([])), "");
        assert_eq!(parse_translate_response(&serde_json::json!("x")), "");
    }

    #[test]
    fn off_mode_never_translates() {
        let r = maybe_translate("আমি ভালো", TranslateMode::Off);
        assert!(!r.translated);
        assert_eq!(r.text, "আমি ভালো");
    }

    #[test]
    fn url_encoding() {
        let url = build_url("আমি ভালো?", "bn", "en");
        assert!(url.contains("sl=bn&tl=en"));
        assert!(url.contains("%3F"));
        assert!(!url.contains(' '));
    }
}
