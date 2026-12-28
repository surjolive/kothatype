"""KothaType floating mic button (always-on-top) + global hotkey.

Click the mic (or press Ctrl+Alt+Space anywhere) -> speak Bangla/English ->
text is typed/pasted into whatever field is focused on screen. Right-click
the button (or press the language label) to switch বাংলা / English / Auto.
"""
from __future__ import annotations
import threading, tkinter as tk
from .languages import LanguageMode
from .recognizer import Recognizer, RecognizerUnavailable
from .text_insert import normalize_text, ensure_spacing
from . import win_insert

HOTKEY = "ctrl+alt+space"

class KothaTypeApp:
    def __init__(self):
        self.mode = LanguageMode.AUTO
        self.recognizer = Recognizer()
        self.busy = False
        self.root = tk.Tk()
        self.root.title("KothaType")
        self.root.attributes("-topmost", True)
        self.root.resizable(False, False)
        self.mic = tk.Button(self.root, text="🎤 বলুন / Speak", font=("Segoe UI", 14),
                             command=self.toggle_listen, width=18)
        self.mic.pack(padx=8, pady=(8, 2))
        self.lang = tk.Button(self.root, text=self.mode.label,
                              command=self.cycle_language)
        self.lang.pack(padx=8, pady=2)
        self.status = tk.Label(self.root, text=f"Hotkey: {HOTKEY}", wraplength=220)
        self.status.pack(padx=8, pady=(2, 8))
        self._register_hotkey()

    def _register_hotkey(self):
        try:
            import keyboard
            keyboard.add_hotkey(HOTKEY, lambda: self.root.after(0, self.toggle_listen))
        except Exception:
            self.status.config(text="Global hotkey unavailable; use the mic button.")

    def cycle_language(self):
        self.mode = self.mode.next()
        self.lang.config(text=self.mode.label)

    def toggle_listen(self):
        if self.busy: return
        self.busy = True
        self.mic.config(text="🔴 শুনছি… Listening…", state="disabled")
        threading.Thread(target=self._listen_worker, daemon=True).start()

    def _listen_worker(self):
        try:
            focus = win_insert.focused_control()
            result = self.recognizer.listen_once(self.mode)
            text = ensure_spacing(normalize_text(result.text))
            if text:
                method = win_insert.insert_text(text)
                msg = f"✓ {text[:60]}  ({method}, {result.backend})"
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
