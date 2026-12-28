# KothaType — Play Store publish guide / প্লে স্টোরে প্রকাশের গাইড

**Developer: SURJO LIVE | Publisher: SURJO LIVE ([surjolive](https://github.com/surjolive))**

## ⚠️ আগে যা লাগবে (নিজে করতে হবে)

1. **Google Play Developer account** — একবার **$25** ফি দিয়ে
   <https://play.google.com/console> থেকে খুলতে হবে। এই account
   surjolive-কেই নিজে খুলতে হবে; অন্য কেউ খুলে দিতে পারবে না।
   (A Play Developer account costs a one-time $25 and must be created
   by the developer personally.)
2. **Upload keystore** — নিজের কম্পিউটারে বানাতে হবে, password নিজের
   কাছে রাখতে হবে। Keystore হারালে app update করা যাবে না, তাই
   backup রাখুন। **Keystore বা password কখনো GitHub-এ commit করবেন না**
   (`.gitignore`-এ বাদ দেওয়া আছে)।

## Keystore বানানো (একবার)

```bash
keytool -genkeypair -v \
  -keystore kothatype-upload.jks \
  -alias kothatype \
  -keyalg RSA -keysize 2048 -validity 10000
```

তারপর `android/keystore.properties` ফাইল বানান (commit হবে না):

```properties
storeFile=/absolute/path/to/kothatype-upload.jks
storePassword=YOUR_PASSWORD
keyAlias=kothatype
keyPassword=YOUR_PASSWORD
```

## Signed AAB বানানো

```bash
cd android
./gradlew bundleRelease
# → app/build/outputs/bundle/release/app-release.aab
```

`keystore.properties` থাকলে AAB ওই key দিয়ে sign হবে; না থাকলে
unsigned build হবে (শুধু যাচাইয়ের জন্য, Play-তে দেওয়া যাবে না)।
Release build-এ R8 minify + resource shrink চালু আছে।

> Note: Play Store থেকে install হলে update Play Store-ই দেবে; GitHub
> Releases auto-update (REQUEST_INSTALL_PACKAGES) sideload version-এর
> জন্য। Play version-এর জন্য ওই permission সরিয়ে দেওয়া ভালো, কারণ
> Play policy-তে install-packages permission-এর যুক্তি দেখাতে হয়।

## Store listing draft

- **App name / নাম:** KothaType — Voice Typing বাংলা
- **Short description (EN):** Speak Bangla, English or Hindi — it types
  for you, in any app. Voice-open apps too!
- **Short description (বাংলা):** বাংলা, English বা हिन्दी বললেই type হবে
  যেকোনো app-এ। মুখে বলেই app-ও খুলুন!
- **Full description (EN):**
  KothaType is a voice-typing keyboard. Tap the mic in any app —
  Messenger, browser, notes — speak, and the text appears in the field.
  Supports বাংলা, English and हिन्दी, spoken punctuation, voice
  commands ("delete last", "copy last"), a separate translator mode
  (বাংলা ⇄ English, বাংলা ⇄ हिन्दी, on-device), offline voice with
  downloaded language packs, and voice-open apps: say "open YouTube"
  and YouTube launches. Developer: surjolive.
- **Full description (বাংলা):**
  KothaType একটি voice-typing keyboard। যেকোনো app-এ (Messenger,
  browser, notes) 🎤 চাপ দিয়ে বাংলা, English বা हिन्दी বললেই লেখা হয়ে
  যাবে। যতিচিহ্ন মুখে বলা যায় ("কমা", "দাঁড়ি"), voice command আছে
  ("মুছে ফেলো", "কপি করো"), আলাদা translator mode আছে (বাংলা ⇄ English,
  বাংলা ⇄ हिन्दी — ফোনের ভিতরেই অনুবাদ হয়), offline language pack
  থাকলে internet ছাড়াও চলে, আর "YouTube খোলো" বললেই app খুলে যায়।
  Developer: surjolive.
- **Category:** Tools / Productivity
- **Developer:** surjolive — https://github.com/surjolive

## Privacy policy note / প্রাইভেসি

Play Console-এ privacy policy URL লাগবে। মূল কথা:

- Microphone শুধু dictation-এর সময় ব্যবহার হয়; speech recognition
  ফোনের Google speech service দিয়ে হয় (offline pack থাকলে ফোনেই)।
- Translator (ML Kit) ফোনের ভিতরে অনুবাদ করে; লেখা বাইরে যায় না।
- History (শেষ ২০টা লেখা) শুধু ফোনেই থাকে, মুছে ফেলা যায়।
- কোনো account, API key, ads বা tracking নেই।
- Voice-open apps-এর জন্য installed app-এর নাম দেখা হয়
  (`<queries>` launcher intent দিয়ে); `QUERY_ALL_PACKAGES`
  permission ব্যবহার করা হয় **না**, তাই ওই policy ঝামেলা নেই।
  তবু Data safety form-এ "app list দেখা হয় app খোলার জন্য" উল্লেখ
  করা ভালো।

## Checklist

- [ ] Play Developer account ($25)
- [ ] Upload keystore + backup
- [ ] `bundleRelease` signed AAB
- [ ] Privacy policy page (GitHub repo-তে রাখলেও চলবে) + URL
- [ ] Store listing text (উপরে draft), icon 512×512 PNG
      (`android/assets/logo.png` তৈরি আছে), feature
      graphic 1024×500, phone screenshots (কমপক্ষে ২টা)
- [ ] Data safety + content rating form
- [ ] Internal testing track-এ আগে নিজে test, তারপর production
