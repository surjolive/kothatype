"""Persisted user settings for KothaType (Windows).

Stored as JSON under %APPDATA%\\KothaType\\settings.json on Windows
(or ~/.kothatype/settings.json elsewhere). Every setting here actually
takes effect in the app:

- default_language: "bn-BD" / "en-US" / "auto" (LanguageMode values)
- translator_default: "off" / "bn-en" / "en-bn" / "auto"
  (TranslateMode values; OFF by default -- plain dictation first)
- auto_update: check GitHub Releases on startup
- history_enabled: keep the local dictation history (last 20)
- spoken_punctuation: "comma" / "দাঁড়ি" etc. become symbols
- auto_capitalization: capitalize English sentences and "I"
- start_hidden: start hidden in the system tray (--show overrides)
- sound_feedback: short beep when listening starts/stops
- theme: "light" / "dark" floating-window theme

A missing or corrupt file falls back to defaults; unknown keys and
invalid values are ignored, so a hand-edited file can never crash the
app. Saved immediately whenever a setting changes in the UI.

Developer: surjolive (https://github.com/surjolive)
"""
from __future__ import annotations

import json
import os
from dataclasses import dataclass, fields
from pathlib import Path

LANGUAGES = ("bn-BD", "en-US", "auto")
TRANSLATOR_MODES = ("off", "bn-en", "en-bn", "auto")
THEMES = ("light", "dark")

_CHOICES = {
    "default_language": LANGUAGES,
    "translator_default": TRANSLATOR_MODES,
    "theme": THEMES,
}
_BOOL_FIELDS = (
    "auto_update", "history_enabled", "spoken_punctuation",
    "auto_capitalization", "start_hidden", "sound_feedback",
)


def app_data_dir() -> Path:
    base = os.environ.get("APPDATA") or str(Path.home())
    folder = "KothaType" if os.environ.get("APPDATA") else ".kothatype"
    return Path(base) / folder


def default_settings_path() -> Path:
    return app_data_dir() / "settings.json"


@dataclass
class Settings:
    default_language: str = "auto"
    translator_default: str = "off"
    auto_update: bool = True
    history_enabled: bool = True
    spoken_punctuation: bool = True
    auto_capitalization: bool = True
    start_hidden: bool = True
    sound_feedback: bool = False
    theme: str = "light"

    def validated(self) -> "Settings":
        """Return a copy with every invalid value replaced by its default."""
        defaults = Settings()
        clean = {}
        for f in fields(self):
            value = getattr(self, f.name)
            if f.name in _CHOICES:
                if value not in _CHOICES[f.name]:
                    value = getattr(defaults, f.name)
            elif f.name in _BOOL_FIELDS:
                if not isinstance(value, bool):
                    value = getattr(defaults, f.name)
            clean[f.name] = value
        return Settings(**clean)

    @classmethod
    def from_dict(cls, data) -> "Settings":
        if not isinstance(data, dict):
            return cls()
        known = {f.name for f in fields(cls)}
        return cls(**{k: v for k, v in data.items() if k in known}).validated()

    def to_dict(self) -> dict:
        return {f.name: getattr(self, f.name) for f in fields(self)}

    def updated(self, **changes) -> "Settings":
        """New Settings with ``changes`` applied (invalid values ignored)."""
        data = self.to_dict()
        known = set(data)
        for key, value in changes.items():
            if key in known:
                data[key] = value
        return Settings.from_dict(data)


class SettingsStore:
    """Load/save Settings JSON; never raises on bad files or IO errors."""

    def __init__(self, path: Path | None = None):
        self.path = Path(path) if path else default_settings_path()

    def load(self) -> Settings:
        try:
            data = json.loads(self.path.read_text(encoding="utf-8"))
        except Exception:
            return Settings()  # missing/corrupt file -> defaults
        return Settings.from_dict(data)

    def save(self, settings: Settings) -> bool:
        """Persist settings atomically; returns True on success."""
        try:
            self.path.parent.mkdir(parents=True, exist_ok=True)
            tmp = self.path.with_suffix(".json.tmp")
            tmp.write_text(
                json.dumps(settings.validated().to_dict(),
                           ensure_ascii=False, indent=1),
                encoding="utf-8")
            tmp.replace(self.path)
            return True
        except Exception:
            return False  # settings are a convenience; never crash dictation
