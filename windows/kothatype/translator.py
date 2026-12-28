"""Free Bangla <-> English translation, no API key.

Uses Google Translate's public ``translate_a/single`` endpoint (the same
no-key endpoint the translate web page uses) via urllib from the standard
library, so there is no extra dependency. Translation needs internet; on
any failure the original text is returned unchanged so dictation never
breaks -- the caller shows a status note instead.
"""
from __future__ import annotations
import enum, json, urllib.parse, urllib.request
from dataclasses import dataclass
from .languages import detect_script

ENDPOINT = "https://translate.googleapis.com/translate_a/single"

class TranslateMode(enum.Enum):
    OFF = "off"
    BN_TO_EN = "bn-en"   # speak Bangla -> English text inserted
    EN_TO_BN = "en-bn"   # speak English -> Bangla text inserted
    AUTO = "auto"        # detect the spoken language, insert the other one

    @property
    def label(self) -> str:
        return {TranslateMode.OFF: "🌐 Translator: Off",
                TranslateMode.BN_TO_EN: "🌐 বাংলা → English",
                TranslateMode.EN_TO_BN: "🌐 English → বাংলা",
                TranslateMode.AUTO: "🌐 Auto ⇄ (বাংলা/English)"}[self]

    def next(self) -> "TranslateMode":
        order = list(TranslateMode)
        return order[(order.index(self) + 1) % len(order)]

def resolve_direction(mode: TranslateMode, text: str) -> tuple[str, str] | None:
    """Return (source, target) language codes, or None for no translation.

    AUTO looks at the script of what was actually recognized: Bangla script
    becomes English, Latin script becomes Bangla, mixed text is translated
    from whichever script dominates. Text with neither (digits/symbols)
    is left alone.
    """
    if mode is TranslateMode.OFF:
        return None
    if mode is TranslateMode.BN_TO_EN:
        return ("bn", "en")
    if mode is TranslateMode.EN_TO_BN:
        return ("en", "bn")
    script = detect_script(text)
    if script == "bn":
        return ("bn", "en")
    if script == "en":
        return ("en", "bn")
    if script == "mixed":
        bn = sum(1 for c in text if "\u0980" <= c <= "\u09ff")
        en = sum(1 for c in text if c.isascii() and c.isalpha())
        return ("bn", "en") if bn >= en else ("en", "bn")
    return None

@dataclass
class TranslationResult:
    text: str          # translated text, or the original on failure
    translated: bool
    source: str = ""
    target: str = ""
    error: str = ""

def parse_translate_response(payload) -> str:
    """Extract translated text from the endpoint's JSON payload.

    Shape: [[["translated chunk", "original chunk", ...], ...], ...]
    """
    if not isinstance(payload, list) or not payload or not isinstance(payload[0], list):
        return ""
    parts = []
    for chunk in payload[0]:
        if isinstance(chunk, list) and chunk and isinstance(chunk[0], str):
            parts.append(chunk[0])
    return "".join(parts).strip()

def translate_text(text: str, source: str, target: str, timeout: float = 8.0,
                   opener=None) -> TranslationResult:
    """Translate ``text``; never raises. Falls back to the original text."""
    text = (text or "").strip()
    if not text or source == target:
        return TranslationResult(text, False, source, target)
    query = urllib.parse.urlencode(
        {"client": "gtx", "sl": source, "tl": target, "dt": "t", "q": text})
    request = urllib.request.Request(
        f"{ENDPOINT}?{query}", headers={"User-Agent": "KothaType/1.1"})
    try:
        open_fn = opener or urllib.request.urlopen
        with open_fn(request, timeout=timeout) as response:
            payload = json.loads(response.read().decode("utf-8"))
    except Exception as exc:  # offline, timeout, bad JSON, HTTP error...
        return TranslationResult(text, False, source, target, str(exc))
    translated = parse_translate_response(payload)
    if not translated:
        return TranslationResult(text, False, source, target, "empty response")
    return TranslationResult(translated, True, source, target)

def maybe_translate(text: str, mode: TranslateMode, **kwargs) -> TranslationResult:
    """Translate according to ``mode`` (direction resolved from the text)."""
    direction = resolve_direction(mode, text)
    if direction is None:
        return TranslationResult(text, False)
    return translate_text(text, direction[0], direction[1], **kwargs)
