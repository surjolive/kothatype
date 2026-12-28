#!/usr/bin/env node
// KothaType — Bangla + English + Hindi voice typing.
// Developer: SURJO LIVE (https://github.com/surjolive)
// This npm package is the official installer/info CLI: it downloads the
// real apps (Windows EXE / Android APK) from GitHub Releases.
'use strict';

const fs = require('fs');
const path = require('path');
const https = require('https');

const VERSION = require('./package.json').version;
const REPO = 'https://github.com/surjolive/kothatype';
const EXE_URL = REPO + '/releases/latest/download/KothaType.exe';
const APK_URL = REPO + '/releases/latest/download/KothaType.apk';

function printHelp() {
  console.log(`
KothaType ${VERSION} — Kotha bollei type hobe!
Bangla + English + Hindi voice typing for PC and phone.
Developer: SURJO LIVE (${REPO})

Usage:
  npx kothatype            Show info (on Windows: download KothaType.exe)
  npx kothatype --exe      Download the Windows app (KothaType.exe)
  npx kothatype --apk      Download the Android app (KothaType.apk)
  npx kothatype --dir <d>  Download into folder <d> (default: current folder)
  npx kothatype --help     Show this help

Downloads (always the latest release):
  Windows EXE : ${EXE_URL}
  Android APK : ${APK_URL}
  All releases: ${REPO}/releases
`);
}

function printInfo() {
  console.log(`
🎤 KothaType ${VERSION} — Bangla + English + Hindi voice typing
   Kotha bollei type hobe! Speak, and it types into the focused field.

📱 Phone (Android): voice keyboard — mic button, green tick ✅ setup,
   offline voice, Hindi, voice-open apps ("YouTube kholo"), translator
   mode (separate, OFF by default), settings, auto-update.
💻 PC (Windows, Rust, ~5 MB): hidden in system tray, Ctrl+Alt+Space to
   dictate, offline whisper speech, voice-open programs, settings,
   auto-update. No window while dictating.

⬇  Windows EXE : ${EXE_URL}
⬇  Android APK : ${APK_URL}
🌐 GitHub      : ${REPO}
👤 Developer   : SURJO LIVE
`);
}

function download(url, dest, redirects) {
  redirects = redirects || 0;
  if (redirects > 5) return Promise.reject(new Error('Too many redirects'));
  return new Promise((resolve, reject) => {
    https
      .get(url, { headers: { 'User-Agent': 'kothatype-npm-cli' } }, (res) => {
        if ([301, 302, 303, 307, 308].includes(res.statusCode) && res.headers.location) {
          res.resume();
          return resolve(download(res.headers.location, dest, redirects + 1));
        }
        if (res.statusCode !== 200) {
          res.resume();
          return reject(new Error('Download failed: HTTP ' + res.statusCode + ' for ' + url));
        }
        const total = parseInt(res.headers['content-length'] || '0', 10);
        let done = 0;
        const file = fs.createWriteStream(dest);
        res.on('data', (chunk) => {
          done += chunk.length;
          if (total > 0) {
            const pct = Math.floor((done / total) * 100);
            process.stdout.write('\r⬇  Downloading... ' + pct + '% (' +
              (done / 1048576).toFixed(1) + ' MB)');
          }
        });
        res.pipe(file);
        file.on('finish', () => file.close(() => {
          process.stdout.write('\n');
          resolve(dest);
        }));
        file.on('error', reject);
      })
      .on('error', reject);
  });
}

async function main() {
  const args = process.argv.slice(2);
  if (args.includes('--help') || args.includes('-h')) return printHelp();

  let dir = process.cwd();
  const dirIdx = args.indexOf('--dir');
  if (dirIdx !== -1 && args[dirIdx + 1]) dir = path.resolve(args[dirIdx + 1]);

  const wantApk = args.includes('--apk');
  const wantExe = args.includes('--exe');
  const isWindows = process.platform === 'win32';

  if (!wantApk && !wantExe && !isWindows) {
    printInfo();
    console.log('Tip: `npx kothatype --exe` downloads the Windows app,');
    console.log('     `npx kothatype --apk` downloads the Android app.\n');
    return;
  }

  const url = wantApk ? APK_URL : EXE_URL;
  const name = wantApk ? 'KothaType.apk' : 'KothaType.exe';
  fs.mkdirSync(dir, { recursive: true });
  const dest = path.join(dir, name);
  console.log('🎤 KothaType ' + VERSION + ' — downloading ' + name + ' ...');
  await download(url, dest);
  console.log('✅ Saved: ' + dest);
  if (name.endsWith('.exe')) {
    console.log('   Run it — it lives hidden in the system tray.');
    console.log('   Press Ctrl+Alt+Space, speak (Bangla/English/Hindi), text appears.');
    console.log('   First run downloads the offline speech model (~466 MB, Bangla/Hindi script-er jonno boro model), then works offline.');
  } else {
    console.log('   Copy it to your Android phone and install.');
    console.log('   Open KothaType, follow the 3 setup steps (green tick ✅ = done).');
  }
}

main().catch((err) => {
  console.error('❌ ' + err.message);
  console.error('   Manual download: ' + REPO + '/releases');
  process.exit(1);
});
