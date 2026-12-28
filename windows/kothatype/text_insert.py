"""Pure text-insertion helpers (unit-tested on any OS)."""
from __future__ import annotations
import re

# Spoken punctuation commands -> symbols (Bangla + English).
_PUNCT = [
    (r"\b(full stop|period)\b", "."), (r"\bcomma\b", ","),
    (r"\b(question mark)\b", "?"), (r"\b(exclamation mark)\b", "!"),
    (r"\b(new line)\b", "\n"), (r"দাঁড়ি", "।"), (r"কমা", ","),
    (r"প্রশ্নবোধক( চিহ্ন)?", "?"), (r"নতুন লাইন", "\n"),
]

def apply_spoken_punctuation(text: str) -> str:
    for pattern, symbol in _PUNCT:
        text = re.sub(pattern, symbol, text, flags=re.IGNORECASE)
    return text

def normalize_text(text: str) -> str:
    """Clean a recognizer result before inserting it."""
    text = apply_spoken_punctuation(text or "")
    text = re.sub(r"[ \t]+", " ", text)
    text = re.sub(r" +([,.!?।])", r"\1", text)      # no space before punctuation
    text = re.sub(r"\n +", "\n", text)
    return text.strip()

def ensure_spacing(text: str, previous_char: str = "") -> str:
    """Add a separating space when appending after existing text."""
    if not text: return text
    if previous_char and not previous_char.isspace() and not text.startswith((" ", "\n")):
        if text[0] not in ",.!?।":
            return " " + text
    return text

def plan_insertion(text: str) -> str:
    """Choose how to insert: clipboard paste is reliable for Bangla/Unicode
    and long text; direct key events suit short ASCII."""
    if not text: return "none"
    if len(text) > 40 or any(ord(c) > 127 for c in text): return "paste"
    return "type"

def chunk_text(text: str, size: int = 200) -> list[str]:
    return [text[i:i + size] for i in range(0, len(text), size)] or []
