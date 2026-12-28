"""KothaType floating mic button (always-on-top) + global hotkey.

Click the mic (or press Ctrl+Alt+Space anywhere) -> speak Bangla/English ->
text is typed/pasted into whatever field is focused on screen.

Modes are separate, on purpose:
- Normal dictation (default): writes exactly what you said, in the
  language you said it. Nothing is translated.
- Translator mode (separate 🌐 button, OFF by default): speak Bangla and
  English text is inserted, or speak English and Bangla text is inserted.
  Turn it on with the button or by saying "অনুবাদ চালু করো" /
  "translate mode on"; turn it off the same way.

Voice commands: "delete last" / "মুছে ফেলো", "copy last" / "কপি করো",
"new line" / "নতুন লাইন". Spoken punctuation: comma, full stop, দাঁড়ি...
Copy-last shortcut: Ctrl+Alt+C. Recent dictations are kept in a local
history file (last 20, this PC only).

Developer: surjolive (https://github.com/surjolive)
"""
from __future__ import annotations
import threading, tkinter as tk
from .languages import LanguageMode
from .recognizer import Recognizer, RecognizerUnavailable
from .text_insert import cleanup_text, ensure_spacing, parse_voice_command
from .translator import TranslateMode, maybe_translate
from .history import HistoryStore
from . import win_insert

HOTKEY = "ctrl+alt+space"
COPY_HOTKEY = "ctrl+alt+c"
DEVELOPER = "Developer: surjolive (github.com/surjolive)"

class KothaTypeApp:
    def __init__(self):
        self.mode = LanguageMode.AUTO
        self.translate_mode = TranslateMode.OFF  # dictation first, always
        self.recognizer = Recognizer()
        self.history = HistoryStore()
        self.last_inserted = self.history.last()
        self.busy = False
        self.root = tk.Tk()
        self.root.title("KothaType — by surjolive")
        self.root.attributes("-topmost", True)
        self.root.resizable(False, False)
        self.mic = tk.Button(self.root, text="🎤 বলুন / Speak", font=("Segoe UI", 14),
                             command=self.toggle_listen, width=22)
        self.mic.pack(padx=8, pady=(8, 2))
        self.lang = tk.Button(self.root, text=self.mode.label,
                              command=self.cycle_language)
        self.lang.pack(padx=8, pady=2, fill="x")
        self.translate_btn = tk.Button(
            self.root, text=self.translate_mode.label,
            command=self.cycle_translate)
        self.translate_btn.pack(padx=8, pady=2, fill="x")
        self.copy_btn = tk.Button(self.root, text="📋 শেষটা কপি / Copy last",
                                  command=self.copy_last)
        self.copy_btn.pack(padx=8, pady=2, fill="x")
        self.status = tk.Label(
            self.root,
            text=f"Hotkey: {HOTKEY}  •  Copy last: {COPY_HOTKEY}",
            wraplength=240)
        self.status.pack(padx=8, pady=(2, 2))
        tk.Label(self.root, text=DEVELOPER, font=("Segoe UI", 8),
                 fg="#666666").pack(padx=8, pady=(0, 8))
        self._register_hotkeys()

    def _register_hotkeys(self):
        try:
            import keyboard
            keyboard.add_hotkey(HOTKEY, lambda: self.root.after(0, self.toggle_listen))
            keyboard.add_hotkey(COPY_HOTKEY, lambda: self.root.after(0, self.copy_last))
        except Exception:
            self.status.config(text="Global hotkey unavailable; use the mic button.")

    def cycle_language(self):
        self.mode = self.mode.next()
        self.lang.config(text=self.mode.label)

    def cycle_translate(self):
        self.translate_mode = self.translate_mode.next()
        self.translate_btn.config(text=self.translate_mode.label)
        if self.translate_mode is TranslateMode.OFF:
            self.status.config(text="Translator বন্ধ — যা বলবেন, হুবহু তাই লেখা হবে।")
        else:
            self.status.config(text=f"Translator চালু: {self.translate_mode.label}")

    def copy_last(self):
        text = self.last_inserted or self.history.last()
        if not text:
            self.status.config(text="কপি করার মতো কিছু নেই / Nothing to copy yet.")
            return
        if win_insert.copy_to_clipboard(text):
            self.status.config(text=f"📋 কপি হয়েছে: {text[:60]}")
        else:  # non-Windows fallback: Tk clipboard
            self.root.clipboard_clear()
            self.root.clipboard_append(text)
            self.status.config(text=f"📋 কপি হয়েছে: {text[:60]}")

    def toggle_listen(self):
        if self.busy: return
        self.busy = True
        self.mic.config(text="🔴 শুনছি… Listening…", state="disabled")
        threading.Thread(target=self._listen_worker, daemon=True).start()

    def _handle_command(self, command: str) -> str:
        if command == "delete_last":
            count = len(self.last_inserted)
            if count:
                win_insert.delete_chars(count)
                self.last_inserted = ""
                return "🗑 শেষ লেখাটা মুছে ফেলা হয়েছে।"
            return "মোছার মতো কিছু নেই।"
        if command == "copy_last":
            self.root.after(0, self.copy_last)
            return "📋 শেষ লেখাটা কপি করা হচ্ছে…"
        if command == "new_line":
            win_insert.insert_text("\n")
            return "↵ নতুন লাইন।"
        if command == "new_paragraph":
            win_insert.insert_text("\n\n")
            return "↵ নতুন প্যারা।"
        if command == "translate_on":
            if self.translate_mode is TranslateMode.OFF:
                self.translate_mode = TranslateMode.AUTO
            self.root.after(0, lambda: self.translate_btn.config(
                text=self.translate_mode.label))
            return f"🌐 Translator চালু: {self.translate_mode.label}"
        if command == "translate_off":
            self.translate_mode = TranslateMode.OFF
            self.root.after(0, lambda: self.translate_btn.config(
                text=self.translate_mode.label))
            return "🌐 Translator বন্ধ — যা বলবেন, হুবহু তাই লেখা হবে।"
        return ""

    def _listen_worker(self):
        try:
            focus = win_insert.focused_control()
            result = self.recognizer.listen_once(self.mode)
            raw = (result.text or "").strip()
            command = parse_voice_command(raw)
            if command:
                msg = self._handle_command(command)
            elif raw:
                # Normal mode: exactly what was said. Translator mode is a
                # separate, explicit toggle (OFF by default).
                text = cleanup_text(raw)
                note = ""
                if self.translate_mode is not TranslateMode.OFF:
                    tr = maybe_translate(text, self.translate_mode)
                    if tr.translated:
                        text = cleanup_text(tr.text)
                        note = f" 🌐{tr.source}→{tr.target}"
                    else:
                        note = " (অনুবাদ হয়নি — internet দেখুন, মূল লেখাটাই দেওয়া হলো)"
                text = ensure_spacing(text)
                method = win_insert.insert_text(text)
                self.last_inserted = text.strip()
                self.history.add(self.last_inserted)
                msg = f"✓ {text.strip()[:60]}{note}  ({method}, {result.backend})"
            else:
                msg = "কিছু শোনা যায়নি / Nothing heard. Try again."
            if focus.get("window_title"):
                msg += f"\n→ {focus['window_title'][:50]}"
        except (RecognizerUnavailable, RuntimeError) as exc:
            msg = str(exc)
        except Exception as exc:  # mic missing, timeout, etc.
            msg = f"Error: {exc}"
        self.root.after(0, self._done, msg)

    def _done(self, msg: str):
        self.busy = False
        self.mic.config(text="🎤 বলুন / Speak", state="normal")
        self.status.config(text=msg)

    def run(self):
        self.root.mainloop()

def main():
    KothaTypeApp().run()

if __name__ == "__main__":
    main()
