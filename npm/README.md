<p align="center"><img src="https://raw.githubusercontent.com/surjolive/kothatype/main/assets/logo.png" alt="KothaType logo" width="180"></p>

# KothaType — Kotha bollei type hobe!

**Developer: SURJO LIVE | Publisher: SURJO LIVE ([surjolive](https://github.com/surjolive))**

**KothaType** is system-wide voice typing for **PC (Windows)** and
**phone (Android)** in **Bangla, English and Hindi**. Turn it on, speak,
and the text is typed into whatever field is focused — in any app.

## Install / Download

```bash
npx kothatype          # info + on Windows downloads KothaType.exe
npx kothatype --exe    # download the Windows app
npx kothatype --apk    # download the Android app
```

Or download directly from
[GitHub Releases](https://github.com/surjolive/kothatype/releases):
`KothaType.exe` (Windows) and `KothaType.apk` (Android).

## Features

- **Normal dictation (default):** writes exactly what you say, in the
  language you said it — Bangla stays Bangla, English stays English,
  Hindi stays Hindi. Nothing is translated.
- **🌐 Translator mode (separate, OFF by default):** speak Bangla, get
  English text inserted (or English → Bangla, Bangla ⇄ Hindi, Auto).
- **🚀 Voice-open apps:** say "YouTube kholo" / "open Chrome" /
  "Discord खोलो" and the app/program opens — phone and PC.
- **📴 Offline voice:** PC uses on-device whisper speech (model downloads
  once, then no internet needed); phone supports offline language packs.
- **✅ Green tick / ❌ red cross setup (Android):** each setup step shows
  ✅ when done, ❌ when not.
- **🙈 Hidden background mode (Windows):** lives in the system tray, no
  window while dictating — press **Ctrl+Alt+Space**, speak, text appears.
  Built in **Rust**, only ~5 MB.
- **⚙ Settings + 🔄 auto-update** on both phone and PC (updates come
  from GitHub Releases).
- **Voice commands:** "delete last" / "muche felo", "copy last",
  "new line", "onubad chalu/bondho koro", Hindi commands too.
- **Spoken punctuation + auto-capitalization**, history of last 20
  dictations kept on-device only.

## Links

- GitHub: https://github.com/surjolive/kothatype
- Releases: https://github.com/surjolive/kothatype/releases
- Developer: **SURJO LIVE**
- Publisher: **SURJO LIVE**

MIT License.
