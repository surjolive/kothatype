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

def normalize_text(text: str, spoken_punctuation: bool = True) -> str:
    """Clean a recognizer result before inserting it.

    With ``spoken_punctuation`` off (Settings), words like "comma" /
    "দাঁড়ি" are kept as literal words instead of becoming symbols.
    """
    text = text or ""
    if spoken_punctuation:
        text = apply_spoken_punctuation(text)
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

# --- Voice commands -------------------------------------------------------
# When the *whole* utterance is one of these, it is an action, not text.
_COMMANDS = {
    "delete last": "delete_last", "delete that": "delete_last",
    "undo": "delete_last",
    "মুছে ফেলো": "delete_last", "মুছে দাও": "delete_last",
    "শেষটা মুছো": "delete_last", "শেষটা মুছে ফেলো": "delete_last",
    "copy last": "copy_last", "copy that": "copy_last",
    "কপি করো": "copy_last", "কপি করে দাও": "copy_last",
    "new line": "new_line", "নতুন লাইন": "new_line",
    "new paragraph": "new_paragraph", "নতুন প্যারা": "new_paragraph",
    # Translator is a separate mode, OFF by default: plain dictation always
    # writes exactly what was said, in the language it was said. It only
    # turns on from the Translator button or these spoken commands.
    "translate mode on": "translate_on", "translator on": "translate_on",
    "অনুবাদ চালু করো": "translate_on", "ট্রান্সলেটর চালু করো": "translate_on",
    "translate mode off": "translate_off", "translator off": "translate_off",
    "অনুবাদ বন্ধ করো": "translate_off", "ট্রান্সলেটর বন্ধ করো": "translate_off",
}

def parse_voice_command(text: str) -> str | None:
    """Return the command name if the utterance is exactly a command.

    "delete last" / "মুছে ফেলো" -> delete_last, "copy last" / "কপি করো"
    -> copy_last, "new line" / "নতুন লাইন" -> new_line. Anything longer
    is dictation, not a command, so normal sentences are never eaten.
    """
    cleaned = re.sub(r"[.!?।,\s]+$", "", (text or "").strip().lower())
    cleaned = re.sub(r"\s+", " ", cleaned)
    return _COMMANDS.get(cleaned)

def cleanup_text(text: str, spoken_punctuation: bool = True,
                 auto_capitalization: bool = True) -> str:
    """Auto-capitalization + tidy spacing for dictated text.

    Capitalizes the first letter of each English sentence and the pronoun
    "I" (unless ``auto_capitalization`` is off in Settings). Bangla has
    no letter case, so Bangla text passes through apart from spacing
    fixes. Never adds punctuation the user did not say.
    """
    text = normalize_text(text, spoken_punctuation=spoken_punctuation)
    if not text:
        return text
    if auto_capitalization:
        text = re.sub(r"\bi\b", "I", text)
        text = re.sub(r"(^|[.!?।]\s+|\n\s*)([a-z])",
                      lambda m: m.group(1) + m.group(2).upper(), text)
    text = re.sub(r" +([,.!?।])", r"\1", text)
    text = re.sub(r"([,.!?।])(?=[A-Za-z\u0980-\u09FF])", r"\1 ", text)
    return text.strip()
