# KothaType for Android

**Developer: SURJO LIVE | Publisher: SURJO LIVE ([surjolive](https://github.com/surjolive))**

A voice-typing **keyboard** (InputMethodService). Enable it once, then in
any app tap a text field, press 🎤, speak **বাংলা, English or हिन्दी**,
and the text is inserted into that field. System-wide — not browser-only.
Say **"YouTube খোলো"** and YouTube opens.

বাংলা: যেকোনো app-এ text field-এ KothaType keyboard চালু করে 🎤 চাপ
দিয়ে বাংলা, English বা हिन्दी বললেই লেখা হয়ে যাবে। "ইউটিউব খোলো"
বললে YouTube খুলবে — ফোনের যেকোনো app মুখে বলে খোলা যায়।

## Build
Open this folder in Android Studio (or run `./gradlew assembleDebug` with
the Android SDK installed) → `app/build/outputs/apk/debug/app-debug.apk`.
Install the APK, open KothaType, follow the 3 setup steps
(mic permission → enable keyboard → select KothaType; ✅ green tick =
done, ❌ red cross = pending).
For Play Store release (signed AAB) see [PLAY_STORE.md](PLAY_STORE.md).

## Modes & features
- **Normal dictation (default):** exactly what you say, in the language
  you said it. Never translated.
- **Languages:** language button cycles বাংলা → English → हिन्दी → Auto.
- **🌐 Translator (separate button, OFF by default):** cycles
  Off → বাংলা → English → English → বাংলা → বাংলা → हिन्दी →
  हिन्दी → বাংলা → Auto ⇄. On-device ML Kit translation; models
  download once (internet needed the first time — use the download
  button in the KothaType app), then translation works offline. If a
  model is not downloaded yet, the original text is inserted and the
  download starts in the background.
- **🚀 Voice-open apps:** say the whole command "YouTube খোলো" /
  "ইউটিউব খোলো" / "open WhatsApp" / "कैमरा खोलो" (keyboard mic or the
  app's voice test) and that app launches. Bangla/Hindi spoken names
  are matched to installed apps (ইউটিউব=YouTube, ফ্রি ফায়ার=Free Fire,
  বিকাশ=bKash, …). Normal sentences are never eaten — only an exact
  open-pattern triggers it.
- **📴 Offline voice:** Settings toggle (default ON) prefers on-device
  recognition. Download offline language packs (বাংলা/English/हिन्दी)
  via the "Offline language pack download" button in the app. If no
  pack is installed for the language, you get a Bangla hint instead of
  a silent failure; turn the toggle off to always use online
  recognition.
- **Voice commands:** "মুছে ফেলো" / "delete last" / "मिटा दो",
  "কপি করো" / "copy last" / "कॉपी करो", "নতুন লাইন" / "new line" /
  "नई लাইন", "অনুবাদ চালু/বন্ধ করো" / "अनुवाद चालू/बंद करो".
- Spoken punctuation (কমা, দাঁড়ি, comma, full stop, कॉमा, पूर्ण
  विराम...), English auto-capitalization, 📋 copy-last button, and a
  recent-history list (last 20, stored only on the phone).
- **⚙ Settings:** default language, translator default, offline voice,
  auto-update check, history on/off + clear, spoken punctuation,
  auto-capitalization, vibration/sound, keyboard theme, partial
  results — all persisted, applied when the keyboard opens.
- **🔄 Auto-update:** checks GitHub Releases
  (surjolive/kothatype) and downloads the new APK; Android still asks
  you to tap Install once (OS rule for sideloaded apps).
- **App icon:** the approved neon mic speech-bubble logo
  ([assets/logo.png](assets/logo.png)) as adaptive icon + PNG mipmaps.

## Notes / সীমাবদ্ধতা
- Uses Android's built-in SpeechRecognizer (Google speech service):
  no API key. Online recognition quality/availability depends on the
  device; **offline voice depends on the device's downloaded language
  pack** for বাংলা/English/हिन्दी — not every phone has a Bangla pack.
- Auto mode listens with the Bangla model (also catches common English
  words); pick English/हिन्दी explicitly for pure English/Hindi.
- Requires Android 8.0+ and a device with speech recognition available.

**Developer: SURJO LIVE | Publisher: SURJO LIVE ([surjolive](https://github.com/surjolive))**
