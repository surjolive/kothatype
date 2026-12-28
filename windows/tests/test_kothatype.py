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
