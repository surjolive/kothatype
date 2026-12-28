import sys, unittest
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from kothatype.languages import LanguageMode, detect_script
from kothatype.text_insert import (normalize_text, ensure_spacing,
                                   plan_insertion, chunk_text)

class LanguageTests(unittest.TestCase):
    def test_cycle(self):
        self.assertIs(LanguageMode.BANGLA.next(), LanguageMode.ENGLISH)
        self.assertIs(LanguageMode.AUTO.next(), LanguageMode.BANGLA)
    def test_locale(self):
        self.assertEqual(LanguageMode.BANGLA.recognizer_locale, "bn-BD")
        self.assertEqual(LanguageMode.AUTO.recognizer_locale, "bn-BD")
    def test_detect(self):
        self.assertEqual(detect_script("আমি ভালো আছি"), "bn")
        self.assertEqual(detect_script("I am fine"), "en")
        self.assertEqual(detect_script("আমি fine আছি"), "mixed")
        self.assertEqual(detect_script("123"), "none")

class TextTests(unittest.TestCase):
    def test_normalize(self):
        self.assertEqual(normalize_text("  hello   world  "), "hello world")
        self.assertEqual(normalize_text("hello comma world full stop"), "hello, world.")
        self.assertEqual(normalize_text("আমি ভালো আছি দাঁড়ি"), "আমি ভালো আছি।")
    def test_spacing(self):
        self.assertEqual(ensure_spacing("world", "o"), " world")
        self.assertEqual(ensure_spacing("world", " "), "world")
        self.assertEqual(ensure_spacing(", ok", "o"), ", ok")
    def test_plan(self):
        self.assertEqual(plan_insertion(""), "none")
        self.assertEqual(plan_insertion("hello"), "type")
        self.assertEqual(plan_insertion("আমি"), "paste")
        self.assertEqual(plan_insertion("x" * 41), "paste")
    def test_chunk(self):
        self.assertEqual(chunk_text("abcdef", 2), ["ab", "cd", "ef"])
        self.assertEqual(chunk_text(""), [])

if __name__ == "__main__":
    unittest.main()

import io, json, tempfile
from kothatype.text_insert import cleanup_text, parse_voice_command
from kothatype.translator import (TranslateMode, resolve_direction,
                                  parse_translate_response, translate_text,
                                  maybe_translate)
from kothatype.history import HistoryStore

class CleanupTests(unittest.TestCase):
    def test_capitalize(self):
        self.assertEqual(cleanup_text("hello world. i am fine"),
                         "Hello world. I am fine")
        self.assertEqual(cleanup_text("hello comma world full stop"),
                         "Hello, world.")
    def test_bangla_unchanged_case(self):
        self.assertEqual(cleanup_text("আমি ভালো আছি দাঁড়ি"), "আমি ভালো আছি।")

class CommandTests(unittest.TestCase):
    def test_commands(self):
        self.assertEqual(parse_voice_command("delete last"), "delete_last")
        self.assertEqual(parse_voice_command("মুছে ফেলো"), "delete_last")
        self.assertEqual(parse_voice_command("Copy last."), "copy_last")
        self.assertEqual(parse_voice_command("কপি করো"), "copy_last")
        self.assertEqual(parse_voice_command("new line"), "new_line")
        self.assertEqual(parse_voice_command("নতুন লাইন"), "new_line")
        self.assertEqual(parse_voice_command("অনুবাদ চালু করো"), "translate_on")
        self.assertEqual(parse_voice_command("translator off"), "translate_off")
    def test_sentences_are_not_commands(self):
        self.assertIsNone(parse_voice_command("delete last week's file"))
        self.assertIsNone(parse_voice_command("আমি কপি করো বলিনি"))

class TranslateDirectionTests(unittest.TestCase):
    def test_off_by_default_no_translation(self):
        self.assertIsNone(resolve_direction(TranslateMode.OFF, "আমি ভালো আছি"))
        result = maybe_translate("আমি ভালো আছি", TranslateMode.OFF)
        self.assertFalse(result.translated)
        self.assertEqual(result.text, "আমি ভালো আছি")
    def test_explicit_directions(self):
        self.assertEqual(resolve_direction(TranslateMode.BN_TO_EN, "x"), ("bn", "en"))
        self.assertEqual(resolve_direction(TranslateMode.EN_TO_BN, "x"), ("en", "bn"))
    def test_auto_detects_script(self):
        self.assertEqual(resolve_direction(TranslateMode.AUTO, "আমি ভালো আছি"),
                         ("bn", "en"))
        self.assertEqual(resolve_direction(TranslateMode.AUTO, "I am fine"),
                         ("en", "bn"))
        self.assertIsNone(resolve_direction(TranslateMode.AUTO, "123"))
    def test_cycle_returns_to_off(self):
        mode = TranslateMode.OFF
        for _ in range(4):
            mode = mode.next()
        self.assertIs(mode, TranslateMode.OFF)

class _FakeResponse(io.BytesIO):
    def __enter__(self): return self
    def __exit__(self, *args): self.close()

class TranslateNetworkTests(unittest.TestCase):
    def test_parse_response(self):
        payload = [[["I am fine", "আমি ভালো আছি", None, None, 3]], None, "bn"]
        self.assertEqual(parse_translate_response(payload), "I am fine")
        self.assertEqual(parse_translate_response([]), "")
        self.assertEqual(parse_translate_response("junk"), "")
    def test_translate_with_mock_opener(self):
        payload = json.dumps([[["I am fine", "আমি ভালো আছি"]]]).encode()
        seen = {}
        def opener(request, timeout=None):
            seen["url"] = request.full_url
            return _FakeResponse(payload)
        result = translate_text("আমি ভালো আছি", "bn", "en", opener=opener)
        self.assertTrue(result.translated)
        self.assertEqual(result.text, "I am fine")
        self.assertIn("sl=bn", seen["url"]); self.assertIn("tl=en", seen["url"])
    def test_offline_fallback_keeps_original(self):
        def opener(request, timeout=None):
            raise OSError("no internet")
        result = translate_text("আমি ভালো আছি", "bn", "en", opener=opener)
        self.assertFalse(result.translated)
        self.assertEqual(result.text, "আমি ভালো আছি")
        self.assertTrue(result.error)

class HistoryTests(unittest.TestCase):
    def test_add_last_and_cap(self):
        with tempfile.TemporaryDirectory() as tmp:
            store = HistoryStore(path=Path(tmp) / "h.json", max_items=3)
            self.assertEqual(store.last(), "")
            for text in ["এক", "two", "তিন", "four"]:
                store.add(text)
            self.assertEqual(store.last(), "four")
            self.assertEqual([i["text"] for i in store.load()],
                             ["four", "তিন", "two"])
            store.add("four")  # consecutive duplicate ignored
            self.assertEqual(len(store.load()), 3)
            store.clear()
            self.assertEqual(store.load(), [])

from kothatype.tray import (TrayIcon, TrayState, close_action,
                            decide_start_hidden, parse_args,
                            CMD_TOGGLE_DICTATION, CMD_SHOW_WINDOW,
                            CMD_HIDE_WINDOW, CMD_QUIT, COMMAND_CALLBACKS)

class TrayStateTests(unittest.TestCase):
    def test_hidden_by_default(self):
        # Background by default; --show or no tray means visible window.
        self.assertTrue(decide_start_hidden(show_flag=False, tray_available=True))
        self.assertFalse(decide_start_hidden(show_flag=True, tray_available=True))
        self.assertFalse(decide_start_hidden(show_flag=False, tray_available=False))
        self.assertFalse(parse_args([]).show)
        self.assertTrue(parse_args(["--show"]).show)

    def test_close_hides_to_tray(self):
        self.assertEqual(close_action(tray_available=True), "hide")
        self.assertEqual(close_action(tray_available=False), "quit")

    def test_tooltip_shows_listening(self):
        idle = TrayState(listening=False)
        self.assertIn("Ctrl+Alt+Space", idle.tooltip())
        listening = TrayState(listening=True)
        self.assertIn("Listening", listening.tooltip())
        self.assertLessEqual(len(listening.tooltip()), 127)

    def test_menu_reflects_state(self):
        hidden = dict((cmd, label) for cmd, label in
                      TrayState(window_visible=False).menu_items() if cmd)
        self.assertIn(CMD_SHOW_WINDOW, hidden)
        self.assertNotIn(CMD_HIDE_WINDOW, hidden)
        self.assertIn("Start dictation", hidden[CMD_TOGGLE_DICTATION])
        self.assertIn(CMD_QUIT, hidden)

        shown = dict((cmd, label) for cmd, label in
                     TrayState(window_visible=True, listening=True).menu_items()
                     if cmd)
        self.assertIn(CMD_HIDE_WINDOW, shown)
        self.assertIn("Stop dictation", shown[CMD_TOGGLE_DICTATION])

    def test_menu_labels_carry_modes(self):
        items = TrayState(language_label="বাংলা",
                          translate_label="🌐 Translator: OFF").menu_items()
        labels = [label for _, label in items if label]
        self.assertTrue(any("বাংলা" in label for label in labels))
        self.assertTrue(any("Translator" in label for label in labels))
        # Every menu command maps to an app callback name.
        for cmd, _ in items:
            if cmd is not None:
                self.assertIn(cmd, COMMAND_CALLBACKS)

    def test_tray_unavailable_off_windows_is_safe(self):
        # Headless/non-Windows: start reports unavailable and every other
        # call is a safe no-op, so the app falls back to showing its window.
        tray = TrayIcon(callbacks={})
        if sys.platform.startswith("win"):
            self.skipTest("real tray on Windows; covered by CI packaging")
        self.assertFalse(tray.start())
        tray.update(listening=True)
        self.assertTrue(tray.state.listening)
        tray.balloon("KothaType", "test", error=True)  # must not raise
        tray.stop()  # must not raise

class _FakeWidget:
    def __init__(self, *args, **kwargs):
        self.kwargs = kwargs
        self.calls = []
    def pack(self, **kwargs): self.calls.append(("pack", kwargs))
    def config(self, **kwargs): self.calls.append(("config", kwargs))
    def title(self, text): self.calls.append(("title", text))
    def attributes(self, *args): self.calls.append(("attributes", args))
    def resizable(self, *args): pass
    def protocol(self, *args): self.calls.append(("protocol", args))
    def withdraw(self): self.calls.append(("withdraw",))
    def deiconify(self): self.calls.append(("deiconify",))
    def lift(self): self.calls.append(("lift",))
    def destroy(self): self.calls.append(("destroy",))
    def after(self, _ms, fn, *args): fn(*args)
    def clipboard_clear(self): pass
    def clipboard_append(self, text): self.calls.append(("clipboard", text))
    def mainloop(self): pass

class HiddenAppTests(unittest.TestCase):
    """App-level hidden behavior with tkinter/keyboard/tray mocked out."""
    def _make_app(self, tray_available=True, start_hidden=True):
        import types
        from unittest import mock
        fake_tk = types.SimpleNamespace(Tk=_FakeWidget, Button=_FakeWidget,
                                        Label=_FakeWidget)
        fake_keyboard = types.SimpleNamespace(
            add_hotkey=mock.Mock(), unhook_all_hotkeys=mock.Mock())
        fake_tray = mock.Mock()
        fake_tray.start.return_value = tray_available
        with mock.patch.dict(sys.modules, {"tkinter": fake_tk,
                                           "keyboard": fake_keyboard}):
            sys.modules.pop("kothatype.app", None)
            import kothatype.app as app_module
            with mock.patch.object(app_module, "TrayIcon",
                                   return_value=fake_tray):
                app = app_module.KothaTypeApp(start_hidden=start_hidden,
                                              auto_update=False)
        app._fake_tray = fake_tray
        app._fake_keyboard = fake_keyboard
        return app

    def test_starts_hidden_and_hotkeys_registered(self):
        app = self._make_app()
        self.assertFalse(app.window_visible)
        self.assertIn(("withdraw",), app.root.calls)
        hotkeys = [c.args[0] for c in app._fake_keyboard.add_hotkey.call_args_list]
        self.assertEqual(hotkeys, ["ctrl+alt+space", "ctrl+alt+c"])

    def test_show_flag_and_no_tray_fallback(self):
        self.assertTrue(self._make_app(start_hidden=False).window_visible)
        # No tray -> window must stay reachable, never hidden with no way back.
        app = self._make_app(tray_available=False)
        self.assertTrue(app.window_visible)
        app.hide_window()
        self.assertTrue(app.window_visible)

    def test_dictation_hides_window_and_error_balloon_no_popup(self):
        app = self._make_app(start_hidden=False)
        self.assertTrue(app.window_visible)
        with __import__("unittest.mock", fromlist=["mock"]).patch(
                "threading.Thread") as thread:
            app.toggle_listen()
            thread.assert_called_once()
        self.assertFalse(app.window_visible)  # hidden while speaking
        app._fake_tray.update.assert_any_call(listening=True)
        app._done("mic error", error=True)
        self.assertFalse(app.busy)
        self.assertFalse(app.window_visible)  # stays hidden, no popup
        app._fake_tray.balloon.assert_called_once()
        self.assertTrue(app._fake_tray.balloon.call_args.kwargs["error"])

    def test_close_hides_instead_of_quitting(self):
        app = self._make_app(start_hidden=False)
        app._on_close()
        self.assertFalse(app.window_visible)
        self.assertNotIn(("destroy",), app.root.calls)

import io, json, tempfile, urllib.error
from pathlib import Path
from kothatype import updater
from kothatype.tray import CMD_CHECK_UPDATE, CMD_INSTALL_UPDATE

class _FakeResponse(io.BytesIO):
    def __enter__(self): return self
    def __exit__(self, *args): self.close()

def _release_opener(payload, capture=None):
    def opener(request, timeout=None):
        if capture is not None:
            capture.append(request)
        return _FakeResponse(json.dumps(payload).encode("utf-8"))
    return opener

def _release(tag, assets=None):
    return {"tag_name": tag,
            "html_url": f"https://github.com/surjolive/kothatype/releases/{tag}",
            "assets": assets if assets is not None else [
                {"name": "KothaType.apk", "size": 10,
                 "browser_download_url": "https://example.test/KothaType.apk"},
                {"name": "KothaType.exe", "size": 4,
                 "browser_download_url": "https://example.test/KothaType.exe"}]}

class UpdaterTests(unittest.TestCase):
    def test_version_compare(self):
        self.assertEqual(updater.parse_version("v1.3.0"), (1, 3, 0))
        self.assertEqual(updater.parse_version("1.3"), (1, 3))
        self.assertEqual(updater.parse_version("garbage"), ())
        self.assertTrue(updater.is_newer("v1.3.0", "1.2.0"))
        self.assertTrue(updater.is_newer("v2.0", "1.9.9"))
        self.assertFalse(updater.is_newer("v1.2.0", "1.2.0"))
        self.assertFalse(updater.is_newer("v1.1.9", "1.2.0"))
        self.assertFalse(updater.is_newer("", "1.2.0"))

    def test_newer_release_selects_exe_asset(self):
        seen = []
        result = updater.check_for_update(
            current="1.2.0", opener=_release_opener(_release("v1.3.0"), seen))
        self.assertEqual(result.status, "update")
        self.assertEqual(result.info.version, "1.3.0")
        self.assertTrue(result.info.download_url.endswith("KothaType.exe"))
        self.assertEqual(result.info.size, 4)
        # GitHub API needs a User-Agent; we must send one.
        self.assertIn("KothaType", seen[0].get_header("User-agent"))

    def test_current_and_older_are_up_to_date(self):
        for tag in ("v1.2.0", "v1.1.0"):
            result = updater.check_for_update(
                current="1.2.0", opener=_release_opener(_release(tag)))
            self.assertEqual(result.status, "current", tag)
            self.assertIsNone(result.info)

    def test_no_release_and_offline_never_raise(self):
        def not_found(request, timeout=None):
            raise urllib.error.HTTPError(request.full_url, 404, "nf", {}, None)
        self.assertEqual(updater.check_for_update(opener=not_found).status,
                         "no_release")
        def offline(request, timeout=None):
            raise urllib.error.URLError("no internet")
        self.assertEqual(updater.check_for_update(opener=offline).status,
                         "error")

    def test_newer_without_exe_asset_is_error(self):
        payload = _release("v9.9.9", assets=[
            {"name": "KothaType.apk", "size": 1,
             "browser_download_url": "https://example.test/KothaType.apk"}])
        result = updater.check_for_update(
            current="1.2.0", opener=_release_opener(payload))
        self.assertEqual(result.status, "error")

    def test_download_verifies_size(self):
        info = updater.UpdateInfo("1.3.0", "v1.3.0",
                                  "https://example.test/KothaType.exe", size=4)
        with tempfile.TemporaryDirectory() as tmp:
            path = updater.download_update(
                info, dest_dir=tmp,
                opener=lambda req, timeout=None: _FakeResponse(b"EXE!"))
            self.assertEqual(path.read_bytes(), b"EXE!")
            bad = updater.UpdateInfo("1.3.0", "v1.3.0", info.download_url,
                                     size=99)
            with self.assertRaises(IOError):
                updater.download_update(
                    bad, dest_dir=tmp,
                    opener=lambda req, timeout=None: _FakeResponse(b"EXE!"))

    def test_dev_mode_never_replaces(self):
        # Not frozen (source/dev): scheduling a replace is a no-op and
        # must never touch sys.executable (the Python interpreter).
        self.assertFalse(updater.is_frozen())
        self.assertIsNone(updater.schedule_self_replace("new.exe"))

    def test_replace_script_waits_replaces_relaunches(self):
        script = updater.build_replace_script(
            r"C:\Temp\KothaType-1.3.0.exe", r"C:\Apps\KothaType.exe", 4242)
        self.assertIn("4242", script)
        self.assertIn(r'copy /Y "C:\Temp\KothaType-1.3.0.exe" '
                      r'"C:\Apps\KothaType.exe"', script)
        self.assertIn(r'start "" "C:\Apps\KothaType.exe"', script)
        self.assertIn('del "%~f0"', script)

    def test_tray_menu_update_items(self):
        plain = dict((c, l) for c, l in TrayState().menu_items() if c)
        self.assertIn(CMD_CHECK_UPDATE, plain)
        self.assertNotIn(CMD_INSTALL_UPDATE, plain)
        ready = dict((c, l) for c, l in
                     TrayState(update_version="1.3.0").menu_items() if c)
        self.assertIn("1.3.0", ready[CMD_INSTALL_UPDATE])
        for cmd in (CMD_CHECK_UPDATE, CMD_INSTALL_UPDATE):
            self.assertIn(cmd, COMMAND_CALLBACKS)

    def test_app_update_downloaded_then_dev_install_reports(self):
        app = HiddenAppTests()._make_app()
        info = updater.UpdateInfo("1.3.0", "v1.3.0",
                                  "https://example.test/KothaType.exe")
        app._update_downloaded(info, Path("KothaType-1.3.0.exe"))
        app._fake_tray.update.assert_any_call(update_version="1.3.0")
        app._fake_tray.balloon.assert_called()  # "নতুন update" balloon
        # Dev mode install: reports, does not exit or replace anything.
        app.install_update()
        self.assertNotIn(("destroy",), app.root.calls)
        # Quit with a pending update in dev mode just quits.
        app.quit()
        self.assertIn(("destroy",), app.root.calls)

from kothatype.settings import Settings, SettingsStore
from kothatype.tray import CMD_SETTINGS

class SettingsStoreTests(unittest.TestCase):
    def test_defaults(self):
        s = Settings()
        self.assertEqual(s.default_language, "auto")
        self.assertEqual(s.translator_default, "off")  # dictation first
        self.assertTrue(s.auto_update)
        self.assertTrue(s.history_enabled)
        self.assertTrue(s.spoken_punctuation)
        self.assertTrue(s.auto_capitalization)
        self.assertTrue(s.start_hidden)
        self.assertFalse(s.sound_feedback)
        self.assertEqual(s.theme, "light")

    def test_save_load_roundtrip(self):
        with tempfile.TemporaryDirectory() as tmp:
            store = SettingsStore(path=Path(tmp) / "KothaType" / "settings.json")
            self.assertEqual(store.load(), Settings())  # missing -> defaults
            changed = Settings(default_language="bn-BD",
                               translator_default="bn-en", auto_update=False,
                               history_enabled=False, spoken_punctuation=False,
                               auto_capitalization=False, start_hidden=False,
                               sound_feedback=True, theme="dark")
            self.assertTrue(store.save(changed))
            self.assertEqual(store.load(), changed)
            on_disk = json.loads(store.path.read_text(encoding="utf-8"))
            self.assertEqual(on_disk["theme"], "dark")
            self.assertEqual(on_disk["default_language"], "bn-BD")

    def test_corrupt_and_invalid_fall_back(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "settings.json"
            store = SettingsStore(path=path)
            path.write_text("{not json!!", encoding="utf-8")
            self.assertEqual(store.load(), Settings())
            path.write_text(json.dumps({
                "default_language": "xx", "theme": "neon",
                "auto_update": "yes", "sound_feedback": True,
                "unknown_key": 123}), encoding="utf-8")
            loaded = store.load()
            self.assertEqual(loaded.default_language, "auto")   # invalid
            self.assertEqual(loaded.theme, "light")             # invalid
            self.assertTrue(loaded.auto_update)                 # not a bool
            self.assertTrue(loaded.sound_feedback)              # valid kept

    def test_updated_ignores_unknown_and_invalid(self):
        s = Settings().updated(theme="dark", nope=1, auto_update="x")
        self.assertEqual(s.theme, "dark")
        self.assertTrue(s.auto_update)
        self.assertFalse(hasattr(s, "nope"))

class SettingsEffectTests(unittest.TestCase):
    def test_cleanup_toggles(self):
        self.assertEqual(cleanup_text("hello comma world full stop"),
                         "Hello, world.")
        self.assertEqual(
            cleanup_text("hello comma world", spoken_punctuation=False),
            "Hello comma world")
        self.assertEqual(
            cleanup_text("hello world. i am fine",
                         auto_capitalization=False),
            "hello world. i am fine")
        self.assertEqual(cleanup_text("আমি ভালো আছি দাঁড়ি",
                                      spoken_punctuation=False),
                         "আমি ভালো আছি দাঁড়ি")

    def test_tray_menu_has_settings(self):
        items = dict((c, l) for c, l in TrayState().menu_items() if c)
        self.assertIn("Settings", items[CMD_SETTINGS])
        self.assertEqual(COMMAND_CALLBACKS[CMD_SETTINGS], "open_settings")

class _FakeVar:
    def __init__(self, value=None): self._value = value
    def get(self): return self._value
    def set(self, value): self._value = value

class SettingsAppTests(unittest.TestCase):
    """Settings applied in the app, tkinter/keyboard/tray mocked."""
    def _make_app(self, settings=None, start_hidden=None, auto_update=True):
        import types
        from unittest import mock
        fake_tk = types.SimpleNamespace(
            Tk=_FakeWidget, Toplevel=_FakeWidget, Button=_FakeWidget,
            Label=_FakeWidget, Frame=_FakeWidget,
            Checkbutton=_FakeWidget, Radiobutton=_FakeWidget,
            StringVar=_FakeVar, BooleanVar=_FakeVar)
        fake_keyboard = types.SimpleNamespace(
            add_hotkey=mock.Mock(), unhook_all_hotkeys=mock.Mock())
        fake_tray = mock.Mock()
        fake_tray.start.return_value = True
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        store = SettingsStore(path=Path(tmp.name) / "settings.json")
        history = HistoryStore(path=Path(tmp.name) / "history.json")
        with mock.patch.dict(sys.modules, {"tkinter": fake_tk,
                                           "keyboard": fake_keyboard}):
            sys.modules.pop("kothatype.app", None)
            import kothatype.app as app_module
            with mock.patch.object(app_module, "TrayIcon",
                                   return_value=fake_tray), \
                 mock.patch.object(app_module.KothaTypeApp, "check_update") \
                    as check:
                app = app_module.KothaTypeApp(
                    start_hidden=start_hidden, auto_update=auto_update,
                    settings=settings or Settings(),
                    settings_store=store, history=history)
        app._fake_tray = fake_tray
        app._check_update = check
        app._module = app_module
        return app

    def test_defaults_drive_language_translator_theme(self):
        app = self._make_app(settings=Settings(
            default_language="en-US", translator_default="en-bn",
            theme="dark"))
        self.assertIs(app.mode, LanguageMode.ENGLISH)
        self.assertIs(app.translate_mode, TranslateMode.EN_TO_BN)
        # Dark theme applied to the floating window at startup.
        bg_calls = [kw.get("bg") for name, kw in
                    [(c[0], c[1]) for c in app.root.calls if c[0] == "config"]]
        self.assertIn("#202020", bg_calls)

    def test_start_hidden_setting_and_show_override(self):
        self.assertFalse(self._make_app().window_visible)  # default hidden
        shown = self._make_app(settings=Settings(start_hidden=False))
        self.assertTrue(shown.window_visible)
        # --show (start_hidden=False) overrides a hidden setting.
        override = self._make_app(settings=Settings(start_hidden=True),
                                  start_hidden=False)
        self.assertTrue(override.window_visible)

    def test_auto_update_gating(self):
        on = self._make_app(settings=Settings(auto_update=True))
        on._check_update.assert_called_once_with(manual=False)
        off = self._make_app(settings=Settings(auto_update=False))
        off._check_update.assert_not_called()
        # Turning it on in Settings checks immediately.
        from unittest import mock
        with mock.patch.object(off, "check_update") as check:
            off.update_settings(auto_update=True)
            check.assert_called_once_with(manual=False)
        self.assertTrue(off.settings_store.load().auto_update)

    def test_update_settings_persists_and_applies(self):
        app = self._make_app()
        app.update_settings(default_language="bn-BD",
                            translator_default="bn-en", theme="dark",
                            history_enabled=False)
        self.assertIs(app.mode, LanguageMode.BANGLA)
        self.assertIs(app.translate_mode, TranslateMode.BN_TO_EN)
        saved = app.settings_store.load()
        self.assertEqual(saved.default_language, "bn-BD")
        self.assertEqual(saved.theme, "dark")
        self.assertFalse(saved.history_enabled)
        # Cycling language/translator persists the new default too.
        app.cycle_language()
        self.assertEqual(app.settings_store.load().default_language, "en-US")
        app.cycle_translate()
        self.assertEqual(app.settings_store.load().translator_default,
                         "en-bn")

    def test_history_toggle_and_clear(self):
        app = self._make_app()
        app.history.add("আগের লেখা")
        app.last_inserted = "আগের লেখা"
        app.clear_history()
        self.assertEqual(app.history.load(), [])
        self.assertEqual(app.last_inserted, "")
        # History off: copy-last must not resurrect stored history.
        app.history.add("গোপন")
        app.update_settings(history_enabled=False)
        app.copy_last()
        texts = [kw.get("text", "") for name, kw in
                 [(c[0], c[1]) for c in app.status.calls if c[0] == "config"]]
        self.assertTrue(any("কিছু নেই" in t for t in texts))

    def test_settings_window_opens_and_toggles_save(self):
        app = self._make_app()
        win = app.open_settings()
        self.assertIsNotNone(win)
        self.assertIs(app.open_settings(), win)  # singleton, lifts existing
        # Simulate flipping the sound-feedback checkbox.
        var = app._settings_vars["sound_feedback"]
        var.set(True)
        app.update_settings(sound_feedback=bool(var.get()))
        self.assertTrue(app.settings_store.load().sound_feedback)
        # Tray entry shows the window and opens settings.
        app.hide_window()
        self.assertFalse(app.window_visible)
        app.open_settings_from_tray()
        self.assertTrue(app.window_visible)
        app._close_settings()
        self.assertIsNone(app._settings_window)

    def test_beep_gated_by_setting(self):
        from unittest import mock
        app = self._make_app(settings=Settings(sound_feedback=True))
        with mock.patch.object(app._module, "beep") as beep:
            with mock.patch("threading.Thread"):
                app.toggle_listen()
            beep.assert_called_once_with(True, frequency=880)
            app._done("ok")
            beep.assert_called_with(True, frequency=660)
        # beep() itself: disabled -> False, enabled off-Windows -> False.
        self.assertFalse(app._module.beep(False))
        if not sys.platform.startswith("win"):
            self.assertFalse(app._module.beep(True))
