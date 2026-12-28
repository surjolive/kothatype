"""Recent dictation history (local JSON file, newest first).

Stored under %APPDATA%\\KothaType on Windows (or ~/.kothatype elsewhere).
Only the last MAX_ITEMS inserted texts are kept, on this PC only -- nothing
is uploaded anywhere. Used by the "copy last" button/hotkey.
"""
from __future__ import annotations
import json, os, time
from pathlib import Path

MAX_ITEMS = 20

def default_history_path() -> Path:
    base = os.environ.get("APPDATA") or str(Path.home())
    folder = Path(base) / ("KothaType" if os.environ.get("APPDATA") else ".kothatype")
    return folder / "history.json"

class HistoryStore:
    def __init__(self, path: Path | None = None, max_items: int = MAX_ITEMS):
        self.path = Path(path) if path else default_history_path()
        self.max_items = max_items

    def load(self) -> list[dict]:
        try:
            data = json.loads(self.path.read_text(encoding="utf-8"))
            return [item for item in data if isinstance(item, dict)
                    and isinstance(item.get("text"), str)]
        except Exception:
            return []

    def add(self, text: str) -> list[dict]:
        text = (text or "").strip()
        items = self.load()
        if not text:
            return items
        if items and items[0].get("text") == text:
            return items  # no consecutive duplicates
        items.insert(0, {"text": text, "time": int(time.time())})
        items = items[: self.max_items]
        try:
            self.path.parent.mkdir(parents=True, exist_ok=True)
            self.path.write_text(json.dumps(items, ensure_ascii=False, indent=1),
                                 encoding="utf-8")
        except Exception:
            pass  # history is a convenience; never break dictation for it
        return items

    def last(self) -> str:
        items = self.load()
        return items[0]["text"] if items else ""

    def clear(self) -> None:
        try:
            self.path.unlink(missing_ok=True)
        except Exception:
            pass
