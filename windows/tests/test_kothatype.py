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
