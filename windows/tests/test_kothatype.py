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
                app = app_module.KothaTypeApp(start_hidden=start_hidden)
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
