# KothaType — কথা বললেই type হবে

**KothaType** is system-wide voice typing for **PC (Windows)** and
**phone (Android)**. Turn it on, tap/click any text field on screen,
speak in **Bangla or English**, and the text is automatically typed/pasted
there — Messenger, browser, Word, notes, any app. **Not browser-only.**

**KothaType** হলো PC ও ফোন দুই জায়গার জন্য voice typing। চালু করে
স্ক্রিনের যেকোনো text field-এ click/tap করে বাংলা বা English বললেই
লেখা হয়ে যাবে — যেকোনো app-এ। শুধু browser-এর জন্য নয়।

## 📱 Phone (Android) — `android/`
KothaType is a voice keyboard. Build/install the APK (Android Studio →
`assembleDebug`), open the app and follow the 3 steps: microphone
permission → enable KothaType keyboard in Settings → select it. Then in
any app: tap a text field → 🎤 → speak → text appears.
Language button: বাংলা / English / Auto. See `android/README.md`.

## 💻 PC (Windows) — `windows/`
Floating always-on-top mic button + global hotkey **Ctrl+Alt+Space**.
Click the field you want to type in, press the hotkey, speak, and the text
is pasted/typed into the focused field.
Install: `pip install -r windows/requirements.txt` then
`python -m kothatype` (from `windows/`), or build `KothaType.exe` with
`python windows/build_exe.py`. See `windows/README.md`.

## 🔒 Privacy / গোপনীয়তা
- No API key, no account, no tracking. KothaType stores nothing.
- Android uses the phone's built-in Google speech service; Windows uses
  Google's free speech endpoint by default — in both cases audio is
  processed by that speech service and internet is usually required.
- Windows offline option: install `faster-whisper` and recognition runs
  fully on your PC.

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
