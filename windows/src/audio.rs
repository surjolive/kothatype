//! Microphone recording (cpal, Windows) + pure audio helpers.
//! Records mono f32, resamples to 16 kHz for whisper, stops on
//! silence after speech, on hotkey toggle, or at 30 seconds.
//!
//! Developer: surjolive (https://github.com/surjolive)

pub const TARGET_SAMPLE_RATE: u32 = 16_000;
pub const MAX_SECONDS: f32 = 30.0;
/// RMS below this counts as silence (typical quiet-room mic noise).
pub const SILENCE_RMS: f32 = 0.008;
/// Stop after this much trailing silence once speech was heard.
pub const SILENCE_STOP_SECONDS: f32 = 1.2;

pub fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum: f32 = samples.iter().map(|s| s * s).sum();
    (sum / samples.len() as f32).sqrt()
}

/// Live microphone level for the UI meter, written by the cpal
/// callback (audio thread) and read by the UI timer. Stored as
/// RMS * 1000 in an atomic so no lock is taken on either side.
static MIC_LEVEL_MILLI: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub fn set_mic_level(level_rms: f32) {
    let milli = (level_rms.max(0.0) * 1000.0).round() as u32;
    MIC_LEVEL_MILLI.store(milli, std::sync::atomic::Ordering::Relaxed);
}

/// Latest recorded RMS (0.0 when not recording).
pub fn mic_level() -> f32 {
    MIC_LEVEL_MILLI.load(std::sync::atomic::Ordering::Relaxed) as f32 / 1000.0
}

pub fn reset_mic_level() {
    set_mic_level(0.0);
}

/// Map RMS to a 0..=100 meter position. Square-root scaling so
/// normal speech (RMS ~0.02-0.2) visibly moves the bar instead of
/// hugging the left edge; RMS 0.25 and above reads full.
pub fn level_percent(level_rms: f32) -> u32 {
    if level_rms <= 0.0 {
        return 0;
    }
    (((level_rms / 0.25).sqrt() * 100.0).round() as u32).min(100)
}

/// Current meter position, 0..=100.
pub fn mic_level_percent() -> u32 {
    level_percent(mic_level())
}

/// Linear-interpolation resample to 16 kHz mono.
pub fn resample_to_16k(samples: &[f32], from_rate: u32) -> Vec<f32> {
    if from_rate == TARGET_SAMPLE_RATE || samples.is_empty() {
        return samples.to_vec();
    }
    let ratio = from_rate as f64 / TARGET_SAMPLE_RATE as f64;
    let out_len = (samples.len() as f64 / ratio) as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let pos = i as f64 * ratio;
        let idx = pos.floor() as usize;
        let frac = (pos - idx as f64) as f32;
        let a = samples[idx.min(samples.len() - 1)];
        let b = samples[(idx + 1).min(samples.len() - 1)];
        out.push(a + (b - a) * frac);
    }
    out
}

/// True when recording should stop: speech was heard and the trailing
/// window is silent, or the max length is reached.
pub fn should_stop(samples_16k: &[f32]) -> bool {
    let seconds = samples_16k.len() as f32 / TARGET_SAMPLE_RATE as f32;
    if seconds >= MAX_SECONDS {
        return true;
    }
    if seconds < SILENCE_STOP_SECONDS + 0.3 {
        return false;
    }
    let tail_len = (SILENCE_STOP_SECONDS * TARGET_SAMPLE_RATE as f32) as usize;
    let (head, tail) = samples_16k.split_at(samples_16k.len() - tail_len);
    // Speech must have occurred before the silent tail (checked in
    // 100 ms windows so one click does not count as speech for long).
    let window = (TARGET_SAMPLE_RATE / 10) as usize;
    let heard_speech = head
        .chunks(window)
        .filter(|w| rms(w) > SILENCE_RMS)
        .count()
        >= 2;
    heard_speech && rms(tail) <= SILENCE_RMS
}

pub fn has_speech(samples_16k: &[f32]) -> bool {
    let window = (TARGET_SAMPLE_RATE / 10) as usize;
    samples_16k
        .chunks(window)
        .filter(|w| rms(w) > SILENCE_RMS)
        .count()
        >= 2
}

#[cfg(windows)]
pub mod record {
    use super::*;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    /// Record one phrase. `stop_flag` lets the hotkey end recording
    /// early. Returns 16 kHz mono samples.
    pub fn record_phrase(stop_flag: &AtomicBool) -> Result<Vec<f32>, String> {
        reset_mic_level();
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or_else(|| "কোনো microphone পাওয়া যায়নি।".to_string())?;
        let config = device
            .default_input_config()
            .map_err(|e| format!("Microphone config error: {}", e))?;
        let sample_rate = config.sample_rate().0;
        let channels = config.channels() as usize;
        let buffer = Arc::new(Mutex::new(Vec::<f32>::new()));
        let err_fn = |e| eprintln!("KothaType audio error: {}", e);
        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => {
                let buf = buffer.clone();
                device.build_input_stream(
                    &config.into(),
                    move |data: &[f32], _| push_mono(&buf, data, channels),
                    err_fn,
                    None,
                )
            }
            cpal::SampleFormat::I16 => {
                let buf = buffer.clone();
                device.build_input_stream(
                    &config.into(),
                    move |data: &[i16], _| {
                        let converted: Vec<f32> =
                            data.iter().map(|s| *s as f32 / i16::MAX as f32).collect();
                        push_mono(&buf, &converted, channels)
                    },
                    err_fn,
                    None,
                )
            }
            cpal::SampleFormat::U16 => {
                let buf = buffer.clone();
                device.build_input_stream(
                    &config.into(),
                    move |data: &[u16], _| {
                        let converted: Vec<f32> = data
                            .iter()
                            .map(|s| (*s as f32 - 32768.0) / 32768.0)
                            .collect();
                        push_mono(&buf, &converted, channels)
                    },
                    err_fn,
                    None,
                )
            }
            other => return Err(format!("Unsupported microphone format: {:?}", other)),
        }
        .map_err(|e| format!("Microphone open error: {}", e))?;
        stream
            .play()
            .map_err(|e| format!("Microphone start error: {}", e))?;

        let started = std::time::Instant::now();
        loop {
            std::thread::sleep(std::time::Duration::from_millis(100));
            if stop_flag.load(Ordering::SeqCst) {
                break;
            }
            if started.elapsed().as_secs_f32() >= MAX_SECONDS + 2.0 {
                break;
            }
            let snapshot = buffer.lock().unwrap().clone();
            if snapshot.len() as f32 / sample_rate as f32 >= 1.5 {
                let resampled = resample_to_16k(&snapshot, sample_rate);
                if should_stop(&resampled) {
                    break;
                }
            }
        }
        drop(stream);
        reset_mic_level();
        let samples = buffer.lock().unwrap().clone();
        Ok(resample_to_16k(&samples, sample_rate))
    }

    fn push_mono(buffer: &Arc<Mutex<Vec<f32>>>, data: &[f32], channels: usize) {
        // Feed the UI mic meter from every callback chunk.
        let mono: Vec<f32> = if channels <= 1 {
            data.to_vec()
        } else {
            data.chunks(channels)
                .map(|frame| frame.iter().sum::<f32>() / channels as f32)
                .collect()
        };
        set_mic_level(rms(&mono));
        buffer.lock().unwrap().extend_from_slice(&mono);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(seconds: f32, amplitude: f32) -> Vec<f32> {
        vec![amplitude; (seconds * TARGET_SAMPLE_RATE as f32) as usize]
    }

    #[test]
    fn resample_halves_32k() {
        let input = vec![0.5f32; 32_000];
        let out = resample_to_16k(&input, 32_000);
        assert_eq!(out.len(), 16_000);
        assert!(out.iter().all(|s| (*s - 0.5).abs() < 0.001));
        assert_eq!(resample_to_16k(&input, 16_000).len(), 32_000);
    }

    #[test]
    fn silence_stop_after_speech() {
        let mut samples = tone(1.0, 0.2);
        samples.extend(tone(1.3, 0.0));
        assert!(should_stop(&samples));
        assert!(has_speech(&samples));
    }

    #[test]
    fn no_stop_while_speaking_or_silent_start() {
        assert!(!should_stop(&tone(2.0, 0.2)));
        assert!(!should_stop(&tone(2.0, 0.0))); // never spoke: keep waiting
        assert!(!has_speech(&tone(2.0, 0.0)));
    }

    #[test]
    fn max_length_stops() {
        assert!(should_stop(&tone(MAX_SECONDS, 0.2)));
    }

    #[test]
    fn mic_level_meter_scaling() {
        assert_eq!(level_percent(0.0), 0);
        assert_eq!(level_percent(-1.0), 0);
        // Silence threshold barely registers; normal speech is
        // clearly visible; loud input saturates at 100.
        assert!(level_percent(SILENCE_RMS) < 25);
        assert!((40..=80).contains(&level_percent(0.1)));
        assert_eq!(level_percent(0.25), 100);
        assert_eq!(level_percent(1.0), 100);
        set_mic_level(0.1);
        assert!((mic_level() - 0.1).abs() < 0.001);
        assert_eq!(mic_level_percent(), level_percent(0.1));
        reset_mic_level();
        assert_eq!(mic_level_percent(), 0);
    }
}
