# KothaType for Windows — Rust version

**Developer: SURJO LIVE | Publisher: SURJO LIVE (https://github.com/surjolive)**

কথা বললেই type হবে — যেকোনো app-এ (Messenger, browser, notes) text
field-এ cursor রেখে app window-র বড় **ON** button চেপে বাংলা, English বা हिन्दी বললেই
লেখা হয়ে যাবে। Speak Bangla, English or Hindi and the text is typed into
whatever field is focused, in any app.

> PC version is **Rust**; the phone version stays **Kotlin** because
> an Android keyboard (IME) must be written in Kotlin/Java.
> PC-রটা Rust, ফোনেরটা Kotlin — Android keyboard-এর জন্য Kotlin-ই লাগে।

## Features / ফিচার

- **App window (phone app-er moto):** EXE খুললেই KothaType window —
  বড় ON/OFF button, setup ✅/❌, voice test, settings, history,
  Developer: SURJO LIVE. ON করলে শুনতেই থাকে আর বললেই focused
  field-এ type হয়, OFF করলে থামে। **F9 চাপলেও ON/OFF হবে।**
- **System tray:** window X চাপলে tray-তে যায় (বন্ধ হয় না), tray
  icon click করলে window আবার খোলে, right-click menu: window খুলুন /
  ON-OFF / শেষটা copy / update / quit.
- **Offline speech:** whisper.cpp (whisper-rs) multilingual model
  `ggml-small` (~466 MB) প্রথমবার চালালে
  `%APPDATA%\KothaType\models`-এ download হয় (progress tray
  tooltip-এ), তারপর internet ছাড়াই চলে, audio PC-র বাইরে যায় না।
  Model download না হলে app সৎভাবে error জানায়, ভুয়া লেখা বসায় না।
- **ভাষা / Language:** বাংলা / English / हिन्दी / Auto (whisper নিজে
  ভাষা detect করে, মেশানো কথাও ধরে)।
- **🌐 Translator — আলাদা mode, default OFF:** normal mode-এ যা
  বলবেন হুবহু তাই লেখা হবে, translate হবে না। Tray menu থেকে
  Translator চালু করলেই বাংলা→English / English→বাংলা / Auto হবে
  (free, no API key; translation-এ internet লাগে, fail হলে মূল
  লেখাটাই বসে)।
- **Voice commands:** "মুছে ফেলো / delete last / मिटाओ", "কপি করো /
  copy last", "নতুন লাইন / new line / नई लाइन", "নতুন প্যারা",
  "অনুবাদ চালু/বন্ধ করো"। Spoken punctuation (কমা, দাঁড়ি, comma,
  full stop, कॉमा) আর auto-capitalization আছে।
- **🚀 Voice-open apps:** "YouTube খোলো", "open Chrome", "Discord
  খোলো", "ফ্রি ফায়ার খোলো" বললেই program চালু হবে — Start Menu-র
  installed program, পরিচিত path (Chrome, Discord, OBS, VS Code,
  emulator…), system tool (Notepad, Calculator, Settings, Explorer)
  আর web app (YouTube, Facebook, WhatsApp Web…)। না পেলে status
  জানাবে, crash হবে না।
- **⚙ Settings (tray menu):** language, translator, auto-update,
  history, punctuation, capitalization, start-hidden, sound, theme —
  সব toggle সঙ্গে সঙ্গে save হয়
  (`%APPDATA%\KothaType\settings.json`, Python version-এর সাথে
  compatible, তাই দুটো build-এই একই settings থাকে)।
- **History:** শেষ ২০টা dictation শুধু এই PC-তেই
  (`%APPDATA%\KothaType\history.json`)।
- **Auto-update:** GitHub Releases থেকে নতুন `KothaType.exe`
  background-এ download হয়; tray menu থেকে install, বা Quit
  করলেই নিজে replace + relaunch হয়ে update হয়ে যায়।

## Rust only

PC version পুরোপুরি **Rust** — আগের Python version সরিয়ে ফেলা
হয়েছে, backup রাখা হয়নি। Speech offline whisper.cpp, UI শুধু tray
(hidden/background), settings tray menu-তে, EXE-তে নিজস্ব icon
embedded। Version **1.4.0** (Android-এর সাথে একই release line,
auto-update asset নাম `KothaType.exe`)।

## Build

```powershell
cd windows
cargo test --release
cargo build --release   # target\release\KothaType.exe
```

Windows-এ build-এর জন্য Rust (MSVC), CMake আর LLVM/libclang লাগে
(whisper-rs-এর bindgen-এর জন্য)। GitHub Actions
(`.github/workflows/build-rust.yml`) windows-latest-এ test + build
করে `KothaType-Rust-EXE` artifact দেয়।

`--show` flag দিলে startup-এ balloon দিয়ে জানিয়ে দেয়; default
hidden tray mode।

## Privacy

কোনো API key নেই। Speech recognition পুরোপুরি offline (whisper)।
শুধু Translator mode চালু থাকলেই dictated text (audio নয়)
translation-এর জন্য Google-এর কাছে যায়। History/settings শুধু
নিজের PC-তে থাকে।

**Developer: SURJO LIVE | Publisher: SURJO LIVE (https://github.com/surjolive)**
