# KothaType for Android

**Developer: [surjolive](https://github.com/surjolive)**

A voice-typing **keyboard** (InputMethodService). Enable it once, then in
any app tap a text field, press 🎤, speak Bangla or English, and the text
is inserted into that field. System-wide — not browser-only.

## Build
Open this folder in Android Studio (or run `./gradlew assembleDebug` with
the Android SDK installed) → `app/build/outputs/apk/debug/app-debug.apk`.
Install the APK, open KothaType, follow the 3 setup steps
(mic permission → enable keyboard → select KothaType).

## Modes & features
- **Normal dictation (default):** exactly what you say, in the language
  you said it. Never translated.
- **🌐 Translator (separate button, OFF by default):** cycles
  Off → বাংলা → English → English → বাংলা → Auto ⇄. On-device ML Kit
  translation; the bn/en models download once (internet needed the first
  time — use the download button in the KothaType app), then translation
  works offline. If a model is not downloaded yet, the original text is
  inserted and the download starts in the background.
- Voice commands: "মুছে ফেলো" / "delete last", "কপি করো" / "copy last",
  "নতুন লাইন" / "new line", "অনুবাদ চালু/বন্ধ করো".
- Spoken punctuation (কমা, দাঁড়ি, comma, full stop...), English
  auto-capitalization, 📋 copy-last button, and a recent-history list
  (last 20, stored only on the phone) in the KothaType app.

## Notes
- Uses Android's built-in SpeechRecognizer (Google speech service):
  no API key; internet is usually required; quality depends on the device.
- Language button cycles বাংলা → English → Auto.
- Requires Android 8.0+ and a device with speech recognition available.

**Developer: [surjolive](https://github.com/surjolive)**
