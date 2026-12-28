"""Speech recognition backends.

Order of preference (all free, no API key ever):
1. faster-whisper (offline, if installed:  pip install faster-whisper)
2. SpeechRecognition + Google's free web speech endpoint (needs internet,
   no key). Audio is sent to Google only in this fallback mode.
"""
from __future__ import annotations
from dataclasses import dataclass
from .languages import LanguageMode

@dataclass
class RecognitionResult:
    text: str
    backend: str
    locale: str

class RecognizerUnavailable(RuntimeError):
    pass

class Recognizer:
    def __init__(self, whisper_model: str = "small"):
        self.whisper_model = whisper_model
        self._whisper = None

    def available_backends(self) -> list[str]:
        backends = []
        try:
            import faster_whisper  # noqa: F401
            backends.append("faster-whisper (offline)")
        except ImportError:
            pass
        try:
            import speech_recognition  # noqa: F401
            backends.append("google-free (online, no key)")
        except ImportError:
            pass
        return backends

    def listen_once(self, mode: LanguageMode, timeout: float = 8.0,
                    phrase_time_limit: float = 30.0) -> RecognitionResult:
        """Record one phrase from the default microphone and transcribe it."""
        try:
            import speech_recognition as sr
        except ImportError as exc:
            raise RecognizerUnavailable(
                "Install dependencies: pip install -r requirements.txt") from exc
        recognizer = sr.Recognizer()
        recognizer.dynamic_energy_threshold = True
        with sr.Microphone() as source:
            recognizer.adjust_for_ambient_noise(source, duration=0.4)
            audio = recognizer.listen(source, timeout=timeout,
                                      phrase_time_limit=phrase_time_limit)
        locale = mode.recognizer_locale
        # Offline first when available.
        try:
            text = self._transcribe_whisper(audio, locale)
            if text:
                return RecognitionResult(text, "faster-whisper", locale)
        except ImportError:
            pass
        try:
            text = recognizer.recognize_google(audio, language=locale)
        except sr.UnknownValueError:
            return RecognitionResult("", "google-free", locale)
        except sr.RequestError as exc:
            raise RecognizerUnavailable(
                f"Online recognition failed ({exc}). Check internet, or "
                "install faster-whisper for offline use.") from exc
        return RecognitionResult(text, "google-free", locale)

    def _transcribe_whisper(self, audio, locale: str) -> str:
        import io, tempfile, os
        from faster_whisper import WhisperModel
        if self._whisper is None:
            self._whisper = WhisperModel(self.whisper_model, device="cpu",
                                         compute_type="int8")
        wav = audio.get_wav_data(convert_rate=16000)
        with tempfile.NamedTemporaryFile(suffix=".wav", delete=False) as fh:
            fh.write(wav); path = fh.name
        try:
            lang = "bn" if locale.startswith("bn") else "en"
            segments, _ = self._whisper.transcribe(path, language=lang,
                                                   vad_filter=True)
            return " ".join(s.text.strip() for s in segments).strip()
        finally:
            os.unlink(path)
