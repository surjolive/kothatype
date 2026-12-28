"""Language modes for KothaType (Bangla / English / Auto)."""
from __future__ import annotations
import enum, re

class LanguageMode(enum.Enum):
    BANGLA = "bn-BD"
    ENGLISH = "en-US"
    AUTO = "auto"

    @property
    def label(self) -> str:
        return {LanguageMode.BANGLA: "বাংলা", LanguageMode.ENGLISH: "English",
                LanguageMode.AUTO: "Auto (বাংলা+English)"}[self]

    def next(self) -> "LanguageMode":
        order = [LanguageMode.BANGLA, LanguageMode.ENGLISH, LanguageMode.AUTO]
        return order[(order.index(self) + 1) % len(order)]

    @property
    def recognizer_locale(self) -> str:
        # Speech engines take one locale per session. AUTO listens with the
        # Bangla model, which also transcribes common English words; pure
        # English sentences are best dictated in ENGLISH mode.
        return "bn-BD" if self is LanguageMode.AUTO else self.value

_BANGLA_RE = re.compile(r"[\u0980-\u09FF]")
_LATIN_RE = re.compile(r"[A-Za-z]")

def detect_script(text: str) -> str:
    """Return 'bn', 'en', 'mixed' or 'none' based on the characters used."""
    bn, en = bool(_BANGLA_RE.search(text)), bool(_LATIN_RE.search(text))
    if bn and en: return "mixed"
    if bn: return "bn"
    if en: return "en"
    return "none"
