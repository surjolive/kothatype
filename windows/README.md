# KothaType for Windows

System-wide voice typing: click the floating mic button (or press
**Ctrl+Alt+Space** anywhere), speak Bangla or English, and the text is
typed/pasted into whichever field is focused on screen — browser, Word,
Messenger, any app. Not browser-only.

## Install (from source)
1. Install Python 3.11+ from python.org (tick "Add to PATH").
2. `pip install -r requirements.txt`
3. `python -m kothatype`

## Build the EXE
`pip install pyinstaller` then `python build_exe.py` → `dist/KothaType.exe`.

## Speech engine
- Default: Google's free web speech endpoint via SpeechRecognition
  (internet required, **no API key**; audio goes to Google).
- Offline/privacy option: `pip install faster-whisper` — KothaType then
  transcribes locally (first run downloads the free model).

## Notes
- Language button cycles বাংলা → English → Auto.
- Say "comma / full stop / দাঁড়ি / নতুন লাইন" for punctuation.
- Windows security (UIPI): it cannot type into admin-elevated windows
  unless KothaType itself runs as administrator.
