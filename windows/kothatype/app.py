"""KothaType — hidden in the system tray, dictation in the background.

KothaType starts hidden: no window on screen. Press Ctrl+Alt+Space
anywhere -> speak Bangla/English -> text is typed/pasted into whatever
field is focused, while KothaType itself stays hidden in the system
tray (notification area). The tray icon tooltip shows when it is
listening; right-click the tray icon for the menu (start/stop
dictation, language, translator, copy last, show window, quit), or
double-click it to show the floating window. Start with --show to open
the floating window at launch instead.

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

Settings (⚙ button / tray menu): default language, translator default,
auto-update, history, spoken punctuation, auto-capitalization, start
hidden, sound feedback and light/dark theme -- saved immediately to
%APPDATA%\\KothaType\\settings.json and applied without restart where
feasible (start-hidden applies next launch; --show always overrides).

Auto-update: on startup KothaType checks GitHub Releases in the
background; a newer KothaType.exe is downloaded automatically and a
tray balloon announces it. Install it from the tray menu
("⬇ Update install করো") or just quit — a downloaded update installs
and relaunches the new version on quit.

Developer: surjolive (https://github.com/surjolive)
"""
from __future__ import annotations
import threading, tkinter as tk
from .languages import LanguageMode
from .recognizer import Recognizer, RecognizerUnavailable
from .text_insert import cleanup_text, ensure_spacing, parse_voice_command
from .translator import TranslateMode, maybe_translate
from .history import HistoryStore
from .settings import Settings, SettingsStore
from .tray import TrayIcon, TrayState, close_action, decide_start_hidden, parse_args
from . import updater, win_insert
from . import __version__

HOTKEY = "ctrl+alt+space"
COPY_HOTKEY = "ctrl+alt+c"
DEVELOPER = "Developer: surjolive (github.com/surjolive)"

THEMES = {
    "light": {"bg": "#f0f0f0", "fg": "#111111", "button_bg": "#e1e1e1",
              "muted": "#666666"},
    "dark": {"bg": "#202020", "fg": "#f5f5f5", "button_bg": "#333333",
             "muted": "#aaaaaa"},
}

def beep(enabled: bool, frequency: int = 880, duration_ms: int = 120):
    """Short listening start/stop beep (Settings: sound feedback).

    Windows-only via winsound; a safe no-op elsewhere or when disabled.
    Runs in a thread so the UI never stalls on the beep.
    """
    if not enabled:
        return False
    try:
        import winsound
    except Exception:
        return False
    threading.Thread(target=winsound.Beep, args=(frequency, duration_ms),
                     daemon=True, name="kothatype-beep").start()
    return True

class KothaTypeApp:
    def __init__(self, start_hidden: bool | None = None,
                 auto_update: bool = True, settings: Settings | None = None,
                 settings_store: SettingsStore | None = None,
                 history: HistoryStore | None = None):
        # Settings first: defaults drive language/translator/theme/etc.
        self.settings_store = settings_store or SettingsStore()
        self.settings = (settings or self.settings_store.load()).validated()
        self.mode = LanguageMode(self.settings.default_language)
        self.pending_update = None      # UpdateInfo, once downloaded
        self.downloaded_update = None   # Path of the new EXE
        self._update_busy = False
        # Translator default comes from Settings (OFF unless user chose
        # otherwise there): plain dictation first, always by default.
        self.translate_mode = TranslateMode(self.settings.translator_default)
        self.recognizer = Recognizer()
        self.history = history or HistoryStore()
        self.last_inserted = (self.history.last()
                              if self.settings.history_enabled else "")
        self._settings_window = None
        self._settings_vars = {}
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
            text=f"v{__version__}  •  Hotkey: {HOTKEY}  •  Copy last: {COPY_HOTKEY}",
            wraplength=240)
        self.status.pack(padx=8, pady=(2, 2))
        self.developer_label = tk.Label(
            self.root, text=DEVELOPER, font=("Segoe UI", 8), fg="#666666")
        self.developer_label.pack(padx=8, pady=(0, 2))
        self.settings_btn = tk.Button(
            self.root, text="⚙ Settings / সেটিংস",
            command=self.open_settings)
        self.settings_btn.pack(padx=8, pady=2, fill="x")
        self.hide_btn = tk.Button(
            self.root, text="🙈 Background-এ লুকাও / Hide to tray",
            command=self.hide_window)
        self.hide_btn.pack(padx=8, pady=(0, 8), fill="x")
        # System tray: the app lives there, hidden, while dictating.
        self.tray = TrayIcon(
            callbacks={
                "toggle_dictation": lambda: self.root.after(0, self.toggle_listen),
                "cycle_language": lambda: self.root.after(0, self.cycle_language),
                "cycle_translate": lambda: self.root.after(0, self.cycle_translate),
                "copy_last": lambda: self.root.after(0, self.copy_last),
                "show_window": lambda: self.root.after(0, self.show_window),
                "hide_window": lambda: self.root.after(0, self.hide_window),
                "check_update": lambda: self.root.after(
                    0, lambda: self.check_update(manual=True)),
                "install_update": lambda: self.root.after(0, self.install_update),
                "open_settings": lambda: self.root.after(
                    0, self.open_settings_from_tray),
                "quit": lambda: self.root.after(0, self.quit),
            },
            state=TrayState(language_label=self.mode.label,
                            translate_label=self.translate_mode.label))
        self.tray_available = self.tray.start()
        # --show (start_hidden=False) always overrides the setting;
        # otherwise the Settings start-hidden choice decides.
        want_hidden = (self.settings.start_hidden if start_hidden is None
                       else start_hidden)
        self.window_visible = not decide_start_hidden(
            show_flag=not want_hidden, tray_available=self.tray_available)
        if self.window_visible:
            self.tray.update(window_visible=True)
        else:
            self.root.withdraw()  # hidden in tray; hotkeys still work
        self.root.protocol("WM_DELETE_WINDOW", self._on_close)
        self._apply_theme()
        self._register_hotkeys()
        if auto_update and self.settings.auto_update:
            # Quiet background check; never blocks startup or dictation.
            self.check_update(manual=False)

    def _register_hotkeys(self):
        try:
            import keyboard
            keyboard.add_hotkey(HOTKEY, lambda: self.root.after(0, self.toggle_listen))
            keyboard.add_hotkey(COPY_HOTKEY, lambda: self.root.after(0, self.copy_last))
        except Exception:
            self._set_status("Global hotkey unavailable; use the tray menu "
                             "or mic button.", notify=True)

    def _set_status(self, msg: str, notify: bool = False, error: bool = False):
        """Update the (possibly hidden) window; never pop it up. While
        hidden, important messages go to a tray balloon instead."""
        self.status.config(text=msg)
        if notify and not self.window_visible and self.tray_available:
            self.tray.balloon("KothaType", msg, error=error)

    def show_window(self):
        self.window_visible = True
        self.root.deiconify()
        self.root.lift()
        self.tray.update(window_visible=True)

    def hide_window(self):
        if not self.tray_available:
            return  # no tray to hide into; keep the window reachable
        self.window_visible = False
        self.root.withdraw()
        self.tray.update(window_visible=False)

    def _on_close(self):
        # Closing the window hides to tray; Quit lives in the tray menu.
        if close_action(self.tray_available) == "hide":
            self.hide_window()
        else:
            self.quit()

    # -- settings ------------------------------------------------------
    def _apply_theme(self):
        colors = THEMES.get(self.settings.theme, THEMES["light"])
        self.root.config(bg=colors["bg"])
        for widget in (self.mic, self.lang, self.translate_btn,
                       self.copy_btn, self.settings_btn, self.hide_btn):
            widget.config(bg=colors["button_bg"], fg=colors["fg"],
                          activebackground=colors["button_bg"],
                          activeforeground=colors["fg"])
        self.status.config(bg=colors["bg"], fg=colors["fg"])
        self.developer_label.config(bg=colors["bg"], fg=colors["muted"])
        if self._settings_window is not None:
            try:
                self._settings_window.config(bg=colors["bg"])
            except Exception:
                pass

    def update_settings(self, **changes):
        """Apply + persist settings immediately (Settings UI / cycles)."""
        old = self.settings
        self.settings = self.settings.updated(**changes)
        self.settings_store.save(self.settings)
        # Language / translator defaults apply from the next dictation.
        self.mode = LanguageMode(self.settings.default_language)
        self.lang.config(text=self.mode.label)
        self.tray.update(language_label=self.mode.label)
        self.translate_mode = TranslateMode(self.settings.translator_default)
        self._sync_translate_ui()
        if self.settings.theme != old.theme:
            self._apply_theme()
            if self._settings_window is not None:
                # Rebuild the settings window so every row recolors.
                self._close_settings()
                self.open_settings()
        # Keep an open Settings window in sync (e.g. tray cycle).
        for key, var in self._settings_vars.items():
            try:
                var.set(getattr(self.settings, key))
            except Exception:
                pass
        if not self.settings.history_enabled:
            self.last_inserted = ""
        if self.settings.auto_update and not old.auto_update:
            self.check_update(manual=False)  # just turned on: check now
        return self.settings

    def clear_history(self):
        self.history.clear()
        self.last_inserted = ""
        self._set_status("🗑 History মুছে ফেলা হয়েছে / History cleared.",
                         notify=True)

    def open_settings_from_tray(self):
        self.show_window()
        self.open_settings()

    def open_settings(self):
        """Settings window: Bangla+English toggles, saved immediately."""
        if self._settings_window is not None:
            try:
                self._settings_window.deiconify()
                self._settings_window.lift()
                return self._settings_window
            except Exception:
                self._settings_window = None
        colors = THEMES.get(self.settings.theme, THEMES["light"])
        win = tk.Toplevel(self.root)
        self._settings_window = win
        win.title("⚙ KothaType Settings / সেটিংস")
        win.attributes("-topmost", True)
        win.resizable(False, False)
        win.config(bg=colors["bg"])
        win.protocol("WM_DELETE_WINDOW", self._close_settings)
        v = self._settings_vars = {}

        def heading(text):
            tk.Label(win, text=text, font=("Segoe UI", 11, "bold"),
                     bg=colors["bg"], fg=colors["fg"]).pack(
                         anchor="w", padx=12, pady=(10, 2))

        def note(text):
            tk.Label(win, text=text, bg=colors["bg"], fg=colors["muted"],
                     wraplength=320, justify="left").pack(
                         anchor="w", padx=12, pady=(0, 4))

        def radio_row(key, options):
            var = tk.StringVar(value=getattr(self.settings, key))
            v[key] = var
            row = tk.Frame(win, bg=colors["bg"])
            row.pack(anchor="w", padx=12)
            for value, label in options:
                tk.Radiobutton(
                    row, text=label, value=value, variable=var,
                    bg=colors["bg"], fg=colors["fg"],
                    selectcolor=colors["button_bg"],
                    activebackground=colors["bg"],
                    activeforeground=colors["fg"],
                    command=lambda k=key, var=var: self.update_settings(
                        **{k: var.get()})).pack(side="left")

        def check(key, label):
            var = tk.BooleanVar(value=getattr(self.settings, key))
            v[key] = var
            tk.Checkbutton(
                win, text=label, variable=var, bg=colors["bg"],
                fg=colors["fg"], selectcolor=colors["button_bg"],
                activebackground=colors["bg"],
                activeforeground=colors["fg"],
                command=lambda k=key, var=var: self.update_settings(
                    **{k: bool(var.get())})).pack(anchor="w", padx=12)

        heading("ভাষা / Default language")
        radio_row("default_language",
                  [("bn-BD", "বাংলা"), ("en-US", "English"),
                   ("auto", "Auto")])
        heading("🌐 Translator default")
        note("Off থাকলে যা বলবেন হুবহু তাই লেখা হবে, অনুবাদ হবে না। / "
             "Off = exactly what you say, never translated.")
        radio_row("translator_default",
                  [("off", "Off"), ("bn-en", "বাংলা→English"),
                   ("en-bn", "English→বাংলা"), ("auto", "Auto ⇄")])
        heading("সাধারণ / General")
        check("auto_update",
              "🔄 Auto-update check / অটোমেটিক আপডেট চেক")
        check("start_hidden",
              "🙈 Tray-তে লুকিয়ে start / Start hidden in tray "
              "(পরের launch থেকে; --show দিলে window দেখাবে)")
        check("sound_feedback",
              "🔔 Sound feedback beep / শোনা শুরু-শেষে বিপ শব্দ")
        heading("লেখা / Dictation")
        check("spoken_punctuation",
              "Spoken punctuation (comma, দাঁড়ি → , ।)")
        check("auto_capitalization",
              "Auto-capitalization (English বাক্যের শুরু বড় হাতের)")
        check("history_enabled",
              "History রাখো / Keep dictation history (শেষ ২০টা, এই PC-তেই)")
        tk.Button(win, text="🗑 History মুছো / Clear history",
                  bg=colors["button_bg"], fg=colors["fg"],
                  command=self.clear_history).pack(
                      anchor="w", padx=12, pady=(4, 2))
        heading("Theme / থিম")
        radio_row("theme", [("light", "☀ Light"), ("dark", "🌙 Dark")])
        heading("Hotkey")
        note(f"Dictate: {HOTKEY}  •  Copy last: {COPY_HOTKEY} "
             "(fixed)")
        tk.Label(win, text=DEVELOPER, font=("Segoe UI", 8),
                 bg=colors["bg"], fg=colors["muted"]).pack(
                     padx=12, pady=(6, 2))
        tk.Button(win, text="বন্ধ করো / Close", bg=colors["button_bg"],
                  fg=colors["fg"], command=self._close_settings).pack(
                      padx=12, pady=(2, 12), fill="x")
        return win

    def _close_settings(self):
        if self._settings_window is not None:
            try:
                self._settings_window.destroy()
            except Exception:
                pass
            self._settings_window = None

    # -- auto-update ---------------------------------------------------
    def check_update(self, manual: bool = False):
        """Background: check GitHub, auto-download a newer EXE, balloon
        when ready. Manual checks also report 'up to date'/errors."""
        if self._update_busy:
            if manual:
                self._set_status("🔄 Update check চলছে…", notify=True)
            return
        self._update_busy = True
        threading.Thread(target=self._update_worker, args=(manual,),
                         daemon=True, name="kothatype-update").start()

    def _update_worker(self, manual: bool):
        try:
            result = updater.check_for_update()
            if result.status == "update" and result.info is not None:
                info = result.info
                self.root.after(0, self._set_status,
                                f"⬇ নতুন update পাওয়া গেছে v{info.version} — "
                                "download হচ্ছে…", True)
                path = updater.download_update(info)
                self.root.after(0, self._update_downloaded, info, path)
            elif manual:
                # Up to date / no release / offline: tell the user.
                self.root.after(0, self._set_status, result.message, True,
                                result.status == "error")
            # Silent startup check: nothing to report, stay quiet.
        except Exception as exc:  # download failed etc.; never crash
            if manual:
                self.root.after(0, self._set_status,
                                f"Update download হয়নি: {exc}", True, True)
        finally:
            self._update_busy = False

    def _update_downloaded(self, info, path):
        self.pending_update = info
        self.downloaded_update = path
        self.tray.update(update_version=info.version)
        self._set_status(
            f"⬇ নতুন update v{info.version} download হয়ে গেছে। Tray menu "
            "থেকে 'Update install করো' চাপ দিলে, অথবা Quit করলেই "
            "automatic install হয়ে নতুন version চালু হবে।", notify=True)

    def install_update(self):
        """Replace this EXE with the downloaded one and relaunch."""
        if self.downloaded_update is None:
            self._set_status("কোনো update download করা নেই — আগে "
                             "🔄 Update check করো।", notify=True)
            self.check_update(manual=True)
            return
        if not updater.is_frozen():
            # Dev mode: never replace the Python interpreter.
            version = self.pending_update.version if self.pending_update else "?"
            self._set_status(
                f"নতুন version v{version} আছে, কিন্তু এটা dev mode "
                "(source থেকে চলছে) — EXE build-এ automatic install হবে।",
                notify=True)
            return
        try:
            updater.schedule_self_replace(self.downloaded_update)
        except Exception as exc:
            self._set_status(f"Update install শুরু হয়নি: {exc}",
                             notify=True, error=True)
            return
        self.downloaded_update = None  # script owns it now
        self._exit()

    def quit(self):
        # A downloaded update installs (and relaunches the new version)
        # on quit, so updating needs no extra step.
        if self.downloaded_update is not None and updater.is_frozen():
            try:
                updater.schedule_self_replace(self.downloaded_update)
                self.downloaded_update = None
            except Exception:
                pass  # quit normally; update retries next launch
        self._exit()

    def _exit(self):
        try:
            import keyboard
            keyboard.unhook_all_hotkeys()
        except Exception:
            pass
        self.tray.stop()
        self.root.destroy()

    def cycle_language(self):
        # Persist as the new default language too.
        self.update_settings(default_language=self.mode.next().value)
        self._set_status(f"ভাষা / Language: {self.mode.label}", notify=True)

    def cycle_translate(self):
        # Persist as the new translator default too.
        self.update_settings(
            translator_default=self.translate_mode.next().value)
        if self.translate_mode is TranslateMode.OFF:
            self._set_status("Translator বন্ধ — যা বলবেন, হুবহু তাই লেখা হবে।",
                             notify=True)
        else:
            self._set_status(f"Translator চালু: {self.translate_mode.label}",
                             notify=True)

    def copy_last(self):
        text = self.last_inserted or (
            self.history.last() if self.settings.history_enabled else "")
        if not text:
            self._set_status("কপি করার মতো কিছু নেই / Nothing to copy yet.",
                             notify=True)
            return
        if not win_insert.copy_to_clipboard(text):
            # non-Windows fallback: Tk clipboard
            self.root.clipboard_clear()
            self.root.clipboard_append(text)
        self._set_status(f"📋 কপি হয়েছে: {text[:60]}", notify=True)

    def toggle_listen(self):
        if self.busy: return
        self.busy = True
        # While speaking, nothing of KothaType shows on screen: hide the
        # window (if it was open) and indicate listening via tray only.
        self.hide_window()
        self.tray.update(listening=True)
        beep(self.settings.sound_feedback, frequency=880)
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
                self.root.after(0, lambda: self.update_settings(
                    translator_default=TranslateMode.AUTO.value))
                return f"🌐 Translator চালু: {TranslateMode.AUTO.label}"
            return f"🌐 Translator চালু: {self.translate_mode.label}"
        if command == "translate_off":
            self.root.after(0, lambda: self.update_settings(
                translator_default=TranslateMode.OFF.value))
            return "🌐 Translator বন্ধ — যা বলবেন, হুবহু তাই লেখা হবে।"
        return ""

    def _sync_translate_ui(self):
        self.translate_btn.config(text=self.translate_mode.label)
        self.tray.update(translate_label=self.translate_mode.label)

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
                text = cleanup_text(
                    raw,
                    spoken_punctuation=self.settings.spoken_punctuation,
                    auto_capitalization=self.settings.auto_capitalization)
                note = ""
                if self.translate_mode is not TranslateMode.OFF:
                    tr = maybe_translate(text, self.translate_mode)
                    if tr.translated:
                        text = cleanup_text(
                            tr.text,
                            spoken_punctuation=(
                                self.settings.spoken_punctuation),
                            auto_capitalization=(
                                self.settings.auto_capitalization))
                        note = f" 🌐{tr.source}→{tr.target}"
                    else:
                        note = " (অনুবাদ হয়নি — internet দেখুন, মূল লেখাটাই দেওয়া হলো)"
                text = ensure_spacing(text)
                method = win_insert.insert_text(text)
                self.last_inserted = text.strip()
                if self.settings.history_enabled:
                    self.history.add(self.last_inserted)
                msg = f"✓ {text.strip()[:60]}{note}  ({method}, {result.backend})"
            else:
                msg = "কিছু শোনা যায়নি / Nothing heard. Try again."
            if focus.get("window_title"):
                msg += f"\n→ {focus['window_title'][:50]}"
        except (RecognizerUnavailable, RuntimeError) as exc:
            msg, error = str(exc), True
        except Exception as exc:  # mic missing, timeout, etc.
            msg, error = f"Error: {exc}", True
        else:
            error = False
        self.root.after(0, self._done, msg, error)

    def _done(self, msg: str, error: bool = False):
        self.busy = False
        self.tray.update(listening=False)
        beep(self.settings.sound_feedback, frequency=660)
        self.mic.config(text="🎤 বলুন / Speak", state="normal")
        # Stay hidden after dictating; errors reach the user as a tray
        # balloon, never as a popup window.
        self._set_status(msg, notify=error, error=error)

    def run(self):
        self.root.mainloop()

def main(argv=None):
    args = parse_args(argv)
    # --show overrides the Settings start-hidden choice; without it the
    # setting decides (hidden in tray by default).
    KothaTypeApp(start_hidden=False if args.show else None).run()

if __name__ == "__main__":
    main()
