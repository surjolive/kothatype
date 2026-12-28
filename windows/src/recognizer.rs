//! Speech recognition: offline whisper.cpp (whisper-rs) with the
//! multilingual ggml-small model (~466 MB;
//! ggml-base wrote Bangla/Hindi in Urdu/Roman script, small writes
//! correct Devanagari for Hindi and correct Bangla words, which
//! Bangla mode converts to Bangla script -- see text.rs), downloaded on first run to
//! %APPDATA%\KothaType\models. No API key, audio never leaves the PC.
//! If the model is missing and cannot be downloaded, dictation reports
//! an honest error instead of pretending.
//!
//! Developer: surjolive (https://github.com/surjolive)

use std::io::Read;
use std::path::PathBuf;

use crate::settings::app_data_dir;
use crate::text::LanguageMode;

pub const MODEL_NAME: &str = "ggml-small.bin";
pub const MODEL_URL: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin";
/// ggml-small is 487,601,967 bytes (~466 MB); anything far smaller
/// is a failed download (e.g. an old ggml-base left in place).
pub const MODEL_MIN_BYTES: u64 = 400_000_000;

pub fn model_path() -> PathBuf {
    app_data_dir().join("models").join(MODEL_NAME)
}

pub fn model_ready() -> bool {
    std::fs::metadata(model_path())
        .map(|m| m.len() >= MODEL_MIN_BYTES)
        .unwrap_or(false)
}

/// Download the model if needed, reporting 0-100% via `progress`.
pub fn ensure_model(progress: &dyn Fn(u32)) -> Result<PathBuf, String> {
    let path = model_path();
    if model_ready() {
        progress(100);
        return Ok(path);
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(600))
        .build();
    let response = agent
        .get(MODEL_URL)
        .set("User-Agent", "KothaType/1.3")
        .call()
        .map_err(|e| format!("Model download failed: {}", e))?;
    let total: u64 = response
        .header("Content-Length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let part = path.with_extension("bin.part");
    let mut reader = response.into_reader();
    let mut file = std::fs::File::create(&part).map_err(|e| e.to_string())?;
    let mut buf = [0u8; 256 * 1024];
    let mut done: u64 = 0;
    loop {
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        use std::io::Write;
        file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        done += n as u64;
        if total > 0 {
            progress(((done * 100) / total).min(100) as u32);
        }
    }
    drop(file);
    if done < MODEL_MIN_BYTES {
        let _ = std::fs::remove_file(&part);
        return Err(format!(
            "Model download incomplete ({} bytes). Internet check করে আবার চেষ্টা করুন।",
            done
        ));
    }
    std::fs::rename(&part, &path).map_err(|e| e.to_string())?;
    progress(100);
    Ok(path)
}

/// Recognizer backend abstraction (whisper today; keeps the door open
/// for other engines without touching the app logic).
pub trait Recognizer: Send {
    fn transcribe(&mut self, samples_16k: &[f32], mode: LanguageMode)
        -> Result<String, String>;
    fn backend_name(&self) -> &'static str;
}

#[cfg(all(windows, feature = "whisper"))]
pub struct WhisperRecognizer {
    ctx: Option<whisper_rs::WhisperContext>,
}

#[cfg(all(windows, feature = "whisper"))]
impl WhisperRecognizer {
    pub fn new() -> Self {
        WhisperRecognizer { ctx: None }
    }
    fn context(&mut self) -> Result<&whisper_rs::WhisperContext, String> {
        if self.ctx.is_none() {
            let path = ensure_model(&|_| {})?;
            let ctx = whisper_rs::WhisperContext::new_with_params(
                path.to_string_lossy().as_ref(),
                whisper_rs::WhisperContextParameters::default(),
            )
            .map_err(|e| format!("Whisper model load failed: {}", e))?;
            self.ctx = Some(ctx);
        }
        Ok(self.ctx.as_ref().unwrap())
    }
}

#[cfg(all(windows, feature = "whisper"))]
impl Recognizer for WhisperRecognizer {
    fn transcribe(
        &mut self,
        samples_16k: &[f32],
        mode: LanguageMode,
    ) -> Result<String, String> {
        // Whisper needs at least ~1s of audio; pad short phrases.
        let mut samples = samples_16k.to_vec();
        if samples.len() < 16_000 {
            samples.resize(16_000, 0.0);
        }
        let ctx = self.context()?;
        let mut state = ctx
            .create_state()
            .map_err(|e| format!("Whisper state error: {}", e))?;
        // Beam search, not greedy: tested 2026-12-28 on ggml-small,
        // greedy garbled Bangla (". HARRIS JHABO") where beam-5 heard
        // every word. Slower per phrase, but dictation that is wrong
        // is worse than dictation that takes a few seconds.
        let mut params = whisper_rs::FullParams::new(
            whisper_rs::SamplingStrategy::BeamSearch {
                beam_size: 5,
                patience: -1.0,
            },
        );
        params.set_language(mode.whisper_language());
        params.set_translate(false);
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        params.set_suppress_blank(true);
        state
            .full(params, &samples)
            .map_err(|e| format!("Whisper transcription failed: {}", e))?;
        let mut text = String::new();
        for segment in state.as_iter() {
            text.push_str(&segment.to_string());
        }
        let text = text.trim().to_string();
        // Bangla speech comes back in Devanagari script (see
        // text::devanagari_to_bangla). Convert in Bangla mode, and in
        // Auto mode only when whisper itself detected Bangla, so real
        // Hindi dictation keeps its Devanagari.
        let detected_bn = whisper_rs::get_lang_id("bn")
            .map(|id| state.full_lang_id_from_state() == id)
            .unwrap_or(false);
        if mode == LanguageMode::Bangla || (mode == LanguageMode::Auto && detected_bn) {
            Ok(crate::text::devanagari_to_bangla(&text))
        } else {
            Ok(text)
        }
    }
    fn backend_name(&self) -> &'static str {
        "whisper.cpp ggml-small (offline)"
    }
}

/// Fallback used when whisper is not compiled in: honest error, never
/// fake text.
pub struct UnavailableRecognizer;

impl Recognizer for UnavailableRecognizer {
    fn transcribe(
        &mut self,
        _samples_16k: &[f32],
        _mode: LanguageMode,
    ) -> Result<String, String> {
        Err("এই build-এ whisper speech engine নেই। অফিসিয়াল KothaType.exe ব্যবহার করুন।"
            .to_string())
    }
    fn backend_name(&self) -> &'static str {
        "unavailable"
    }
}

pub fn default_recognizer() -> Box<dyn Recognizer> {
    #[cfg(all(windows, feature = "whisper"))]
    {
        Box::new(WhisperRecognizer::new())
    }
    #[cfg(not(all(windows, feature = "whisper")))]
    {
        Box::new(UnavailableRecognizer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_path_under_app_data() {
        let p = model_path();
        assert!(p.ends_with("models/ggml-small.bin") || p.ends_with("models\\ggml-small.bin"));
    }

    #[test]
    fn unavailable_is_honest() {
        let mut r = UnavailableRecognizer;
        assert!(r.transcribe(&[0.0; 16000], LanguageMode::Auto).is_err());
    }
}
