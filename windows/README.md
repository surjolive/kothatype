# KothaType for Windows

**Developer: [surjolive](https://github.com/surjolive)**

System-wide voice typing that runs **hidden in the background**: press
**Ctrl+Alt+Space** anywhere, speak Bangla or English, and the text is
typed/pasted into whichever field is focused on screen — browser, Word,
Messenger, any app. Not browser-only. While you speak, **no KothaType
window shows on screen**; it stays hidden in the system tray
(notification area, bottom-right near the clock). The tray icon's
tooltip shows when it is listening, and errors appear as a small tray
balloon instead of a popup window.

## Background / tray behavior
- Starts hidden in the tray by default. **Right-click the tray icon**
  for the menu: Start/Stop dictation, language, 🌐 Translator, copy
  last, ⚙ Settings, Show/Hide window, Quit. **Double-click** the icon to show the
  floating window.
- Hotkeys work while hidden: **Ctrl+Alt+Space** dictate,
  **Ctrl+Alt+C** copy last.
- Closing the floating window (✖) only hides it back to the tray — the
  app keeps running. Use **Quit** in the tray menu to exit fully.
- Want the window at startup instead? Run `python -m kothatype --show`
  (or `KothaType.exe --show`).
- If the tray icon cannot be created, KothaType falls back to showing
  its window so it is never unreachable.

## Automatic update / অটোমেটিক আপডেট
- KothaType starts, then quietly checks GitHub Releases
  (`surjolive/kothatype`) in the background — dictation is never blocked.
- If a newer version is published, the new `KothaType.exe` downloads
  automatically and a tray balloon announces it
  ("⬇ নতুন update … download হয়ে গেছে").
- Install it either way: right-click the tray icon →
  **⬇ Update install করো**, or simply **Quit** — a downloaded update
  installs on quit and the new version relaunches by itself (hidden in
  the tray, as usual). No manual download/install needed.
- Tray menu **🔄 Update check** checks right now and reports the result.
- Offline or no release yet: nothing happens, no error popup; it tries
  again next launch. Running from source (dev mode) only reports that
  an update exists — it never replaces your Python.

বাংলায়: নতুন version প্রকাশ হলেই PC-র app নিজে নিজে download করে
নেবে; tray menu থেকে install চাপ দিলে, অথবা Quit করলেই, automatic
update হয়ে নতুন version চালু হয়ে যাবে।

## ⚙ Settings / সেটিংস
Open with the **⚙ Settings / সেটিংস** button in the floating window or
**⚙ Settings** in the tray menu. Every change saves immediately to
`%APPDATA%\KothaType\settings.json` and applies without restarting
(start-hidden applies from the next launch; `--show` always overrides
it). Settings:

- **Default language / ডিফল্ট ভাষা:** বাংলা / English / Auto — the
  language dictation starts in (cycling the language button/tray menu
  also updates this default).
- **🌐 Translator default:** Off (default — exactly what you say,
  never translated) / বাংলা→English / English→বাংলা / Auto ⇄.
- **🔄 Auto-update check:** on/off. Off = no startup check against
  GitHub Releases (tray **🔄 Update check** still works manually).
- **🙈 Start hidden in tray:** on (default) = background only, no
  window at startup; off = floating window shows at startup.
- **🔔 Sound feedback beep:** short beep when listening starts/stops.
- **Spoken punctuation:** "comma / দাঁড়ি" → `, ।` on/off (off keeps
  them as literal words).
- **Auto-capitalization:** English sentence starts and "I" on/off.
- **History:** keep the last 20 dictations locally on/off, plus
  **🗑 Clear history** to wipe them now.
- **Theme / থিম:** ☀ Light / 🌙 Dark floating window.
- **Hotkeys (fixed):** Ctrl+Alt+Space dictate, Ctrl+Alt+C copy last.

বাংলায়: ⚙ Settings বাটন বা tray menu থেকে সব setting বদলানো যাবে —
ভাষা, translator, auto-update, history, punctuation, capitalization,
tray-তে লুকিয়ে start, beep শব্দ আর light/dark theme। বদলালেই
সঙ্গে সঙ্গে save হয়ে যাবে, restart লাগবে না (শুধু start-hidden পরের
launch থেকে কাজ করবে)।

## Install (from source)
1. Install Python 3.11+ from python.org (tick "Add to PATH").
2. `pip install -r requirements.txt`
3. `python -m kothatype` (hidden in tray; `--show` for the window)

## Build the EXE
`pip install pyinstaller` then `python build_exe.py` → `dist/KothaType.exe`.

## Speech engine
- Default: Google's free web speech endpoint via SpeechRecognition
  (internet required, **no API key**; audio goes to Google).
- Offline/privacy option: `pip install faster-whisper` — KothaType then
  transcribes locally (first run downloads the free model).

## Modes & features
- **Normal dictation (default):** exactly what you say, in the language
  you said it. Never translated.
- **🌐 Translator (separate button, OFF by default):** cycles
  Off → বাংলা → English → English → বাংলা → Auto ⇄. Uses Google
  Translate's free no-key endpoint, so it needs internet; the dictated
  text (not audio) is sent for translation only while this mode is on.
  If translation fails/offline, the original text is inserted instead.
  You can also say "অনুবাদ চালু করো" / "translate mode on" and
  "অনুবাদ বন্ধ করো" / "translator off".
- Voice commands: "delete last" / "মুছে ফেলো", "copy last" / "কপি করো",
  "new line" / "নতুন লাইন".
- Spoken punctuation (comma, full stop, কমা, দাঁড়ি...), English
  auto-capitalization, 📋 copy-last button + **Ctrl+Alt+C** shortcut,
  and a local history of the last 20 dictations
  (`%APPDATA%\KothaType\history.json`, this PC only).

## Notes
- Language button cycles বাংলা → English → Auto.
- Say "comma / full stop / দাঁড়ি / নতুন লাইন" for punctuation.
- Windows security (UIPI): it cannot type into admin-elevated windows
  unless KothaType itself runs as administrator.

**Developer: [surjolive](https://github.com/surjolive)**
