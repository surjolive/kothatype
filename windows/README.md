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
  last, Show/Hide window, Quit. **Double-click** the icon to show the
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
