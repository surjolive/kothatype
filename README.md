<p align="center"><img src="assets/logo.png" alt="KothaType logo" width="180"></p>

# KothaType — কথা বললেই type হবে

**Developer: SURJO LIVE | Publisher: SURJO LIVE ([surjolive](https://github.com/surjolive))**

**KothaType** is system-wide voice typing for **PC (Windows)** and
**phone (Android)**. Turn it on, tap/click any text field on screen,
speak in **Bangla, English or Hindi**, and the text is automatically typed/pasted
there — Messenger, browser, Word, notes, any app. **Not browser-only.**

**KothaType** হলো PC ও ফোন দুই জায়গার জন্য voice typing। চালু করে
স্ক্রিনের যেকোনো text field-এ click/tap করে বাংলা, English বা हिन्दी বললেই
লেখা হয়ে যাবে — যেকোনো app-এ। শুধু browser-এর জন্য নয়।


## 📸 Screenshots / স্ক্রিনশট

> Preview images below are design previews (প্রিভিউ ছবি) showing how the
> app looks and works.
> নিচের ছবিগুলো প্রিভিউ — app দেখতে কেমন আর কীভাবে কাজ করে তা বোঝানোর
> জন্য।

| Setup ✅ / সেটআপ | Voice keyboard / ভয়েস কীবোর্ড | Settings / সেটিংস |
|---|---|---|
| <img src="assets/screenshots/preview-setup.png" width="240"> | <img src="assets/screenshots/preview-keyboard.png" width="240"> | <img src="assets/screenshots/preview-settings.png" width="240"> |
| ধাপ হয়ে গেলে সবুজ টিক ✅ | বাংলা / English / हिन्दी + 🌐 translator | সব toggle এক জায়গায় |

**PC (Windows, Rust) — app window, big ON/OFF button + F9 key, X = tray-te jabe:**

<img src="assets/screenshots/preview-pc.png" width="640">

**Real screenshot — KothaType.exe running (v1.5.0 app window) / আসল screenshot — EXE run করা অবস্থায় app window:**

<img src="assets/screenshots/run-exe-window.png" width="460">

> Taken by actually running `KothaType.exe` (v1.5.0). ON chap dile
> bollei type hobe, X chaple tray-te thakbe. Setup tick/cross,
> voice test, settings — phone app-er motoi.
> / EXE সত্যি run করে নেওয়া screenshot — ON করলে বললেই type হবে,
> X চাপলে tray-তে থাকবে।

## ✨ Features / ফিচার

- **Normal dictation (default):** writes exactly what you say, in the
  language you said it — Bangla stays Bangla, English stays English.
  Nothing is translated. / Normal mode-এ যা বলবেন, হুবহু সেই ভাষাতেই
  লেখা হবে, অনুবাদ হবে না।
- **🌐 Translator mode (separate, OFF by default):** turn it on with the
  🌐 button (or say "অনুবাদ চালু করো" / "translate mode on") and speak
  Bangla to get English text inserted, or speak English to get Bangla.
  Auto ⇄ detects the spoken language and inserts the other one.
  Android translates on-device with ML Kit (models download once, first
  time needs internet; then it works offline). Windows uses Google
  Translate's free no-key endpoint (internet needed; if offline, the
  original text is inserted instead — dictation never breaks).
- **Voice commands:** "delete last" / "মুছে ফেলো" / "मिटाओ", "copy
  last" / "কপি করো", "new line" / "নতুন লাইন" / "नई लाइन",
  "অনুবাদ চালু/বন্ধ করো".
- **🚀 Voice-open apps (phone + PC):** say "YouTube খোলো", "open
  Chrome", "Discord খোলো" and the app/program launches. / মুখে বললেই
  app খুলে যাবে।
- **Spoken punctuation:** comma, full stop, question mark, কমা, দাঁড়ি,
  প্রশ্নবোধক, নতুন লাইন.
- **Auto-capitalization** for English sentences and the pronoun "I".
- **Copy last + history:** last 20 dictations kept locally on the device
  only (Android: history in the app + 📋 button on the keyboard; Windows:
  Sheshta copy button in the app window).
- **✅ Green tick / ❌ red cross setup (Android):** each setup step shows
  ✅ when done and ❌ when not. / ধাপ হয়ে গেলে সবুজ টিক, না হলে লাল ক্রস।
- **⚙ Settings (phone + PC):** default language, translator default,
  auto-update on/off, history on/off + clear, spoken punctuation,
  auto-capitalization, theme, sound/vibration feedback.
- **🔄 Auto-update:** the app checks GitHub Releases and downloads the new
  version by itself (Android asks you to tap Install once — OS rule).
- **🎤 Voice test (Android):** test your voice inside the app and see the
  exact result or error.
- **🖥 App window + ON/OFF button + F9 toggle (Windows):** opening the
  EXE shows the KothaType window like the phone app — big ON/OFF
  button, setup ✅/❌, voice test, settings, history. ON = it keeps
  listening and types everything you say into the focused field;
  OFF stops. Closing the window (X) minimizes to the system tray,
  tray click reopens it. / EXE খুললেই app window, ON করলে বললেই
  type হবে, X চাপলে tray-তে থাকবে। F9 চাপলেও ON/OFF হবে।

## 📱 Phone (Android) — `android/`
KothaType is a voice keyboard. Build/install the APK (Android Studio →
`assembleDebug`), open the app and follow the 3 steps: microphone
permission → enable KothaType keyboard in Settings → select it. Then in
any app: tap a text field → 🎤 → speak → text appears.
Language button: বাংলা / English / हिन्दी / Auto. Separate 🌐 Translator button (OFF by default). See `android/README.md`.

## 💻 PC (Windows) — `windows/` (Rust)
PC version is **Rust** (phone stays **Kotlin** — an Android keyboard
IME requires it). Opening the EXE shows the app window (like the
phone app): press the big **ON** button, click the field you want
to type in, speak Bangla/English/Hindi, and the text is pasted into
the focused field — it keeps listening until you press OFF. No
F9 key. Closing the window (X) minimizes to the system tray. Speech is **offline**
whisper.cpp — the multilingual ggml-small model (~466 MB) downloads once on
first run to `%APPDATA%\KothaType\models`, then no internet is
needed and audio never leaves the PC. Language / translator /
⚙ Settings / history / update are inside the app window; tray
right-click: open window / ON-OFF / copy last / update / quit. Build: `cd windows && cargo build --release`
(`target\release\KothaType.exe`, icon embedded). See
`windows/README.md`.

## 🔒 Privacy / গোপনীয়তা
- No API key, no account, no tracking. The only thing stored is your
  last 20 dictations, locally on your own device, for copy-last/history.
- Android uses the phone's built-in Google speech service (internet
  usually required). Windows recognition is offline whisper.cpp —
  audio never leaves the PC; the model downloads once on first run.
- Translator: Android (ML Kit) translates on the phone after a one-time
  model download; Windows sends the dictated text (not audio) to Google
  Translate's free endpoint, only while Translator mode is on.

## ⚠️ Honest limitations
- Speech quality depends on mic, noise, and the speech service; Bangla
  works best in বাংলা/Auto mode, pure English in English mode (one
  language model listens at a time — true simultaneous code-switching is
  a speech-engine limit).
- Android needs a device with speech recognition (Google app) and
  Android 8.0+; the keyboard must be enabled in Settings once.
- Windows cannot type into admin-elevated windows unless KothaType also
  runs as administrator (Windows UIPI security).
- Release builds (signed APK / EXE) need the Android SDK / a Windows PC
  with PyInstaller — see each folder's README.

## License
MIT — free and open source.

**Developer: SURJO LIVE | Publisher: SURJO LIVE ([surjolive](https://github.com/surjolive))**

## 🔄 Auto-update / অটো-আপডেট

Android app নিজে GitHub Releases থেকে নতুন version check করে (app খুললেই +
🔄 Update check button)। নতুন APK থাকলে download হয়ে installer খুলবে —
**Install button-টা একবার নিজে চাপ দিতে হবে, এটা Android-এর নিরাপত্তা
নিয়ম, কোনো app-ই এটা এড়াতে পারে না।** Settings থেকে auto-update check
বন্ধও করা যায়।

The Android app checks GitHub Releases for a newer version on open (and via
the 🔄 Update check button), downloads the APK, and opens the system
installer. **You must tap Install once — that is an Android OS security
rule no app can bypass.** Auto-update check can be turned off in ⚙ Settings.
