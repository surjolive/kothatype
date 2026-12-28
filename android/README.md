# KothaType for Android

A voice-typing **keyboard** (InputMethodService). Enable it once, then in
any app tap a text field, press 🎤, speak Bangla or English, and the text
is inserted into that field. System-wide — not browser-only.

## Build
Open this folder in Android Studio (or run `./gradlew assembleDebug` with
the Android SDK installed) → `app/build/outputs/apk/debug/app-debug.apk`.
Install the APK, open KothaType, follow the 3 setup steps
(mic permission → enable keyboard → select KothaType).

## Notes
- Uses Android's built-in SpeechRecognizer (Google speech service):
  no API key; internet is usually required; quality depends on the device.
- Language button cycles বাংলা → English → Auto.
- Requires Android 8.0+ and a device with speech recognition available.
