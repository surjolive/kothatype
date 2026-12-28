package com.kothatype.app

import android.Manifest
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.net.Uri
import android.os.Bundle
import android.provider.Settings as AndroidSettings
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import android.text.Editable
import android.text.TextWatcher
import android.view.inputmethod.InputMethodManager
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat

/**
 * Setup screen: grant mic permission, enable the keyboard, pick it.
 * Each step shows a GREEN TICK ✅ when given/done and a RED CROSS ❌
 * when not, checked live in onResume and after the permission dialog.
 * Also: voice test, translator model download, history, copy-last.
 *
 * Developer: surjolive (https://github.com/surjolive)
 */
class MainActivity : AppCompatActivity(), RecognitionListener {

    private val translator = TranslatorEngine()
    private lateinit var historyView: TextView
    private lateinit var statusLine: TextView
    private lateinit var micStepButton: Button
    private lateinit var enableStepButton: Button
    private lateinit var selectStepButton: Button
    private lateinit var voiceTestButton: Button
    private lateinit var voiceTestResult: TextView
    private var testRecognizer: SpeechRecognizer? = null
    private var testing = false
    private lateinit var updateStatus: TextView
    private lateinit var bubbleStatus: TextView
    private lateinit var bubblePermissionButton: Button
    private lateinit var bubbleToggleButton: Button
    private lateinit var historySearch: EditText
    private lateinit var settingsContainer: LinearLayout
    private var settings = Settings()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL; setPadding(48, 48, 48, 48)
        }
        root.addView(TextView(this).apply {
            text = "KothaType — কথা বললেই type হবে\n" +
                "Developer: SURJO LIVE | Publisher: SURJO LIVE (github.com/surjolive)\n\n" +
                "যেকোনো app-এ (Messenger, browser, notes) text field-এ " +
                "KothaType keyboard চালু করে 🎤 চাপ দিয়ে বাংলা বা English " +
                "বললেই লেখা হয়ে যাবে। Normal mode-এ যা বলবেন, হুবহু " +
                "সেই ভাষাতেই লেখা হবে — অনুবাদ হবে না।\n\n" +
                "🌐 Translator আলাদা mode (default বন্ধ): keyboard-এর 🌐 " +
                "button চাপলে বাংলা বললে English লেখা হবে, English বললে " +
                "বাংলা। মুখেও বলতে পারেন: \"অনুবাদ চালু করো\"।\n\n" +
                "সেটআপ (✅ সবুজ টিক = হয়ে গেছে, ❌ লাল ক্রস = বাকি আছে):"
            textSize = 17f
        })
        statusLine = TextView(this).apply { textSize = 17f }
        root.addView(statusLine)
        micStepButton = Button(this).apply {
            setOnClickListener { requestMic() }
        }
        root.addView(micStepButton)
        enableStepButton = Button(this).apply {
            setOnClickListener {
                startActivity(Intent(AndroidSettings.ACTION_INPUT_METHOD_SETTINGS))
            }
        }
        root.addView(enableStepButton)
        selectStepButton = Button(this).apply {
            setOnClickListener {
                (getSystemService(INPUT_METHOD_SERVICE) as InputMethodManager)
                    .showInputMethodPicker()
            }
        }
        root.addView(selectStepButton)
        voiceTestButton = Button(this).apply {
            text = "🎤 Voice test / ভয়েস টেস্ট — চাপ দিয়ে বলুন"
            setOnClickListener { if (testing) stopVoiceTest() else startVoiceTest() }
        }
        root.addView(voiceTestButton)
        voiceTestResult = TextView(this).apply { textSize = 16f }
        root.addView(voiceTestResult)
        // --- Floating bubble (optional overlay, off until turned on) ---
        root.addView(TextView(this).apply {
            text = "\n🫧 Floating bubble / ভাসমান বাবল (ঐচ্ছিক)\n" +
                "Bubble ON করলে অন্য app-এর উপরেও ছোট 🎤 bubble ভাসবে। " +
                "Tap kore bolun — lekha clipboard-e copy hobe, tarpor " +
                "jekhane likhben sekhane paste korun. Drag করে bubble " +
                "সরানো যায়, long-press করলে এই app খুলবে। সরাসরি " +
                "text field-এ type করতে KothaType keyboard ব্যবহার করুন।"
            textSize = 15f
        })
        bubbleStatus = TextView(this).apply { textSize = 15f }
        root.addView(bubbleStatus)
        bubblePermissionButton = Button(this).apply {
            setOnClickListener { requestOverlayPermission() }
        }
        root.addView(bubblePermissionButton)
        bubbleToggleButton = Button(this).apply {
            setOnClickListener { toggleBubble() }
        }
        root.addView(bubbleToggleButton)
        root.addView(Button(this).apply {
            text = "🌐 Translator model download করুন (প্রথমবার internet লাগবে)"
            setOnClickListener {
                text = "🌐 Download হচ্ছে…"
                translator.downloadAllModels { ok, error ->
                    runOnUiThread {
                        text = if (ok) "🌐 Translator model তৈরি — এখন offline-এও অনুবাদ হবে"
                        else "🌐 Download হয়নি ($error) — internet দেখে আবার চেষ্টা করুন"
                    }
                }
            }
        })
        root.addView(Button(this).apply {
            text = "📥 Offline language pack download (বাংলা/English/हिन्दी)"
            setOnClickListener { openOfflineSpeechSettings() }
        })
        root.addView(Button(this).apply {
            text = "📋 শেষ লেখাটা কপি করুন / Copy last"
            setOnClickListener { copyLast() }
        })
        root.addView(Button(this).apply {
            text = "🔄 Update check / আপডেট দেখুন"
            setOnClickListener { checkForUpdate(manual = true) }
        })
        updateStatus = TextView(this).apply { textSize = 15f }
        root.addView(updateStatus)
        root.addView(TextView(this).apply {
            text = "\n⚙ Settings / সেটিংস"
            textSize = 19f
        })
        settingsContainer = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
        }
        root.addView(settingsContainer)
        historySearch = EditText(this).apply {
            hint = "🔍 History search / আগের লেখা খুঁজুন…"
            textSize = 16f
            addTextChangedListener(object : TextWatcher {
                override fun beforeTextChanged(
                    s: CharSequence?, start: Int, count: Int, after: Int) {}
                override fun onTextChanged(
                    s: CharSequence?, start: Int, before: Int, count: Int) {
                    refreshHistory()
                }
                override fun afterTextChanged(s: Editable?) {}
            })
        }
        root.addView(historySearch)
        historyView = TextView(this).apply { textSize = 15f }
        root.addView(historyView)
        root.addView(TextView(this).apply {
            text = "\nApp খুলতে বলুন: \"YouTube খোলো\" / \"ইউটিউব খোলো\" / " +
                "\"open WhatsApp\" — ফোনের যেকোনো app খুলবে। " +
                "Voice command: \"মুছে ফেলো\" / \"delete last\" / \"मिटा दो\", " +
                "\"কপি করো\" / \"copy last\", \"নতুন লাইন\" / \"new line\"। " +
                "যতিচিহ্ন: \"কমা\", \"দাঁড়ি\", \"comma\", \"full stop\"।\n\n" +
                "Privacy: কোনো API key লাগে না। Speech recognition " +
                "ফোনের Google speech service দিয়ে হয় (internet লাগতে পারে)। " +
                "Translator ফোনের ভিতরেই (ML Kit) অনুবাদ করে — লেখা বাইরে " +
                "যায় না। History শুধু এই ফোনেই থাকে।\n\n" +
                "Developer: SURJO LIVE | Publisher: SURJO LIVE — https://github.com/surjolive"
            textSize = 14f
        })
        setContentView(ScrollView(this).apply { addView(root) })
        settings = AppSettings.load(this)
        buildSettingsUi()
        if (ContextCompat.checkSelfPermission(this, Manifest.permission.RECORD_AUDIO)
            != PackageManager.PERMISSION_GRANTED) requestMic()
        if (settings.autoUpdateCheck) checkForUpdate(manual = false)
    }

    override fun onResume() {
        super.onResume()
        refreshSetupStatus()
        refreshBubbleStatus()
        refreshHistory()
    }

    override fun onRequestPermissionsResult(
        requestCode: Int, permissions: Array<out String>, grantResults: IntArray,
    ) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        refreshSetupStatus()
    }

    private fun currentSetupStatus(): SetupStatus {
        val imm = getSystemService(INPUT_METHOD_SERVICE) as InputMethodManager
        val enabledPackages = imm.enabledInputMethodList.map { it.packageName }
        val defaultIme = AndroidSettings.Secure.getString(
            contentResolver, AndroidSettings.Secure.DEFAULT_INPUT_METHOD)
        return SetupStatus(
            micPermissionGranted = ContextCompat.checkSelfPermission(
                this, Manifest.permission.RECORD_AUDIO) ==
                PackageManager.PERMISSION_GRANTED,
            imeEnabled = isImeEnabled(enabledPackages, packageName),
            imeSelected = isImeSelected(defaultIme, packageName),
        )
    }

    /** ✅ green tick + green styling when done, ❌ red cross + red when not. */
    private fun styleStep(button: Button, number: String, label: String, done: Boolean) {
        button.text = stepLabel(number, label, done)
        if (done) {
            button.setBackgroundColor(Color.rgb(46, 160, 67))   // green
            button.setTextColor(Color.WHITE)
        } else {
            button.setBackgroundColor(Color.rgb(207, 34, 46))   // red
            button.setTextColor(Color.WHITE)
        }
    }

    private fun refreshSetupStatus() {
        if (!::statusLine.isInitialized) return
        val status = currentSetupStatus()
        statusLine.text = status.overallLine()
        statusLine.setTextColor(
            if (status.allDone) Color.rgb(46, 160, 67) else Color.rgb(207, 34, 46))
        styleStep(micStepButton, "১", "Microphone permission দিন",
            status.micPermissionGranted)
        styleStep(enableStepButton, "২", "Keyboard enable করুন (Settings)",
            status.imeEnabled)
        styleStep(selectStepButton, "৩", "KothaType keyboard বেছে নিন",
            status.imeSelected)
    }

    // --- Floating bubble: optional overlay permission + ON/OFF ---
    private fun refreshBubbleStatus() {
        if (!::bubbleStatus.isInitialized) return
        val allowed = FloatingBubbleService.canDrawOverlays(this)
        val running = FloatingBubbleService.isRunning
        bubbleStatus.text = when {
            running -> "✅ Bubble ON আছে — অন্য app-এ গেলেও 🎤 bubble দেখা যাবে"
            allowed -> "✅ Bubble permission দেওয়া আছে — এখন bubble ON করুন"
            else -> "❌ Bubble permission দেওয়া নেই (keyboard ছাড়াও চলবে, " +
                "bubble চাইলে permission দিন)"
        }
        bubbleStatus.setTextColor(
            if (allowed) Color.rgb(46, 160, 67) else Color.rgb(207, 34, 46))
        bubblePermissionButton.text =
            if (allowed) "✅ Floating bubble permission দেওয়া আছে"
            else "🫧 Floating bubble permission দিন (অন্য app-এর উপরে দেখানো)"
        bubbleToggleButton.text =
            if (running) "🫧 Bubble OFF করুন" else "🫧 Bubble ON করুন"
    }

    /** Send the user to the system "display over other apps" screen for
     *  this app; denial is fine -- everything else keeps working. */
    private fun requestOverlayPermission() {
        if (FloatingBubbleService.canDrawOverlays(this)) {
            Toast.makeText(this, "✅ Bubble permission আগেই দেওয়া আছে",
                Toast.LENGTH_SHORT).show()
            refreshBubbleStatus()
            return
        }
        val intents = listOf(
            Intent(AndroidSettings.ACTION_MANAGE_OVERLAY_PERMISSION,
                Uri.parse("package:$packageName")),
            Intent(AndroidSettings.ACTION_MANAGE_OVERLAY_PERMISSION),
        )
        for (intent in intents) {
            try {
                startActivity(intent)
                Toast.makeText(this,
                    "KothaType-এর জন্য \"Allow display over other apps\" ON করুন, " +
                        "তারপর ফিরে এসে Bubble ON করুন",
                    Toast.LENGTH_LONG).show()
                return
            } catch (_: Exception) { }
        }
        Toast.makeText(this,
            "❌ Permission screen খোলা যায়নি — Settings > Apps > KothaType > " +
                "\"Display over other apps\" থেকে Allow করুন",
            Toast.LENGTH_LONG).show()
    }

    private fun toggleBubble() {
        if (FloatingBubbleService.isRunning) {
            FloatingBubbleService.stop(this)
            Toast.makeText(this, "🫧 Bubble OFF করা হয়েছে", Toast.LENGTH_SHORT).show()
            refreshBubbleStatus()
            return
        }
        if (!FloatingBubbleService.canDrawOverlays(this)) {
            Toast.makeText(this,
                "আগে bubble permission দিন, তারপর Bubble ON করুন",
                Toast.LENGTH_LONG).show()
            requestOverlayPermission()
            return
        }
        if (ContextCompat.checkSelfPermission(this, Manifest.permission.RECORD_AUDIO)
            != PackageManager.PERMISSION_GRANTED) {
            Toast.makeText(this,
                "Bubble দিয়ে বলতে microphone permission লাগবে (ধাপ ১)",
                Toast.LENGTH_LONG).show()
            requestMic()
            return
        }
        if (FloatingBubbleService.start(this)) {
            Toast.makeText(this,
                "🫧 Bubble ON — 🎤 bubble tap kore bolun, lekha copy hobe",
                Toast.LENGTH_LONG).show()
        }
        // isRunning flips in the service's onCreate; refresh shortly after
        // as well as immediately so the toggle label is correct.
        bubbleToggleButton.postDelayed({ refreshBubbleStatus() }, 300)
        refreshBubbleStatus()
    }

    // --- Voice test: verify speech recognition inside the app ---
    private fun startVoiceTest() {
        if (ContextCompat.checkSelfPermission(this, Manifest.permission.RECORD_AUDIO)
            != PackageManager.PERMISSION_GRANTED) {
            voiceTestResult.text =
                "❌ আগে microphone permission দিন (ধাপ ১), তারপর voice test করুন"
            requestMic()
            return
        }
        if (!SpeechRecognizer.isRecognitionAvailable(this)) {
            voiceTestResult.text =
                "❌ এই ফোনে speech recognition পাওয়া যাচ্ছে না। " +
                "Google app install/update করে, Settings-এ Google voice " +
                "typing চালু করে আবার চেষ্টা করুন"
            return
        }
        testRecognizer?.destroy()
        testRecognizer = SpeechRecognizer.createSpeechRecognizer(this)
        testRecognizer?.setRecognitionListener(this)
        val intent = Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
            putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL,
                RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
            putExtra(RecognizerIntent.EXTRA_LANGUAGE, settings.defaultLanguage.localeTag)
            putExtra(RecognizerIntent.EXTRA_LANGUAGE_PREFERENCE, settings.defaultLanguage.localeTag)
            putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE, settings.offlineVoice)
            putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true)
            putExtra(RecognizerIntent.EXTRA_MAX_RESULTS, 1)
            putExtra(RecognizerIntent.EXTRA_CALLING_PACKAGE, packageName)
        }
        testing = true
        voiceTestButton.text = "🔴 শুনছি… কিছু বলুন (থামাতে চাপ দিন)"
        voiceTestResult.text = "বলুন…"
        testRecognizer?.startListening(intent)
    }

    private fun stopVoiceTest() {
        testRecognizer?.stopListening()
        testing = false
        voiceTestButton.text = "🎤 Voice test / ভয়েস টেস্ট — চাপ দিয়ে বলুন"
    }

    private fun endVoiceTest(message: String) {
        testing = false
        runOnUiThread {
            voiceTestButton.text = "🎤 Voice test / ভয়েস টেস্ট — চাপ দিয়ে বলুন"
            voiceTestResult.text = message
        }
        testRecognizer?.destroy()
        testRecognizer = null
    }

    override fun onResults(results: Bundle?) {
        val text = results
            ?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)
            ?.firstOrNull()?.trim().orEmpty()
        val spokenApp = parseOpenAppCommand(text)
        if (spokenApp != null) {
            val opened = launchAppByVoice(this, spokenApp)
            endVoiceTest(
                if (opened != null) "🚀 $opened খোলা হচ্ছে…"
                else "❌ \"$spokenApp\" নামে কোনো app পাওয়া যায়নি")
            return
        }
        endVoiceTest(
            if (text.isEmpty()) "❌ কিছু শোনা যায়নি — আবার চেষ্টা করুন"
            else "✅ Voice কাজ করছে! শুনেছি: \"$text\"")
    }

    override fun onPartialResults(partialResults: Bundle?) {
        val text = partialResults
            ?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)
            ?.firstOrNull().orEmpty()
        if (text.isNotEmpty()) runOnUiThread { voiceTestResult.text = "… $text" }
    }

    override fun onError(error: Int) {
        endVoiceTest("❌ Voice test fail: ${speechErrorMessage(error, settings.offlineVoice)}")
    }

    override fun onReadyForSpeech(params: Bundle?) {}
    override fun onBeginningOfSpeech() {}
    override fun onRmsChanged(rmsdB: Float) {}
    override fun onBufferReceived(buffer: ByteArray?) {}
    override fun onEndOfSpeech() {}
    override fun onEvent(eventType: Int, params: Bundle?) {}

    // --- Auto-update via GitHub Releases ---
    private fun currentVersion(): String = try {
        packageManager.getPackageInfo(packageName, 0).versionName ?: "0"
    } catch (_: Exception) { "0" }

    private fun checkForUpdate(manual: Boolean) {
        if (manual) updateStatus.text = "🔄 Update check হচ্ছে…"
        Thread {
            when (val result = UpdateChecker.check(currentVersion())) {
                is UpdateChecker.Result.UpToDate -> runOnUiThread {
                    updateStatus.text =
                        "✅ App up-to-date আছে (version ${result.current})"
                }
                is UpdateChecker.Result.Available -> {
                    UpdateChecker.downloadAndInstall(this, result.info) { msg ->
                        runOnUiThread { updateStatus.text = msg }
                    }
                }
                is UpdateChecker.Result.Failed -> runOnUiThread {
                    if (manual) updateStatus.text = "❌ ${result.message}"
                }
            }
        }.start()
    }

    // --- ⚙ Settings section ---
    private fun saveSettings() {
        AppSettings.save(this, settings)
        buildSettingsUi()
    }

    private fun onOff(value: Boolean) = if (value) "✅ ON" else "❌ OFF"

    private fun buildSettingsUi() {
        if (!::settingsContainer.isInitialized) return
        settingsContainer.removeAllViews()
        fun add(button: Button) = settingsContainer.addView(button)
        add(Button(this).apply {
            text = "🗣 Default language: ${settings.defaultLanguage.label} (বদলাতে চাপ দিন)"
            setOnClickListener {
                settings = settings.copy(
                    defaultLanguage = settings.defaultLanguage.next())
                saveSettings()
            }
        })
        add(Button(this).apply {
            text = "🌐 Translator default: ${settings.translatorDefault.label} (বদলাতে চাপ দিন)"
            setOnClickListener {
                settings = settings.copy(
                    translatorDefault = settings.translatorDefault.next())
                saveSettings()
            }
        })
        add(Button(this).apply {
            text = "🔄 Auto-update check: ${onOff(settings.autoUpdateCheck)}"
            setOnClickListener {
                settings = settings.copy(autoUpdateCheck = !settings.autoUpdateCheck)
                saveSettings()
            }
        })
        add(Button(this).apply {
            text = "🕘 History: ${onOff(settings.historyEnabled)}"
            setOnClickListener {
                settings = settings.copy(historyEnabled = !settings.historyEnabled)
                saveSettings()
            }
        })
        add(Button(this).apply {
            text = "🗑 History মুছে ফেলুন / Clear history"
            setOnClickListener {
                HistoryStore.clear(this@MainActivity)
                refreshHistory()
                Toast.makeText(this@MainActivity,
                    "History মুছে ফেলা হয়েছে", Toast.LENGTH_SHORT).show()
            }
        })
        add(Button(this).apply {
            text = "যতিচিহ্ন (spoken punctuation): ${onOff(settings.spokenPunctuation)}"
            setOnClickListener {
                settings = settings.copy(
                    spokenPunctuation = !settings.spokenPunctuation)
                saveSettings()
            }
        })
        add(Button(this).apply {
            text = "Auto-capitalization: ${onOff(settings.autoCapitalize)}"
            setOnClickListener {
                settings = settings.copy(autoCapitalize = !settings.autoCapitalize)
                saveSettings()
            }
        })
        add(Button(this).apply {
            text = "📳 Vibration/sound feedback: ${onOff(settings.feedbackVibrationSound)}"
            setOnClickListener {
                settings = settings.copy(
                    feedbackVibrationSound = !settings.feedbackVibrationSound)
                saveSettings()
            }
        })
        add(Button(this).apply {
            text = "🎨 Keyboard theme: ${if (settings.darkTheme) "🌙 Dark" else "☀ Light"} (বদলাতে চাপ দিন)"
            setOnClickListener {
                settings = settings.copy(darkTheme = !settings.darkTheme)
                saveSettings()
            }
        })
        add(Button(this).apply {
            text = "📴 Offline voice (internet ছাড়া): ${onOff(settings.offlineVoice)}"
            setOnClickListener {
                settings = settings.copy(offlineVoice = !settings.offlineVoice)
                saveSettings()
            }
        })
        add(Button(this).apply {
            text = "Partial results দেখানো: ${onOff(settings.showPartialResults)}"
            setOnClickListener {
                settings = settings.copy(
                    showPartialResults = !settings.showPartialResults)
                saveSettings()
            }
        })
    }

    private fun refreshHistory() {
        if (!::historyView.isInitialized) return
        val items = HistoryStore.load(this)
        val query = if (::historySearch.isInitialized)
            historySearch.text?.toString().orEmpty() else ""
        val shown = filterHistory(items, query)
        historyView.text = when {
            items.isEmpty() -> "\n🕘 সাম্প্রতিক লেখা: এখনো কিছু নেই"
            shown.isEmpty() ->
                "\n🕘 \"${query.trim()}\" দিয়ে কিছু পাওয়া যায়নি " +
                    "(মোট ${items.size}টা লেখা আছে)"
            query.isBlank() ->
                "\n🕘 সাম্প্রতিক লেখা (সর্বশেষ ${items.size}টা):\n" +
                    shown.joinToString("\n") { "• $it" }
            else ->
                "\n🕘 খুঁজে পাওয়া গেছে ${shown.size}টা (মোট ${items.size}টার মধ্যে):\n" +
                    shown.joinToString("\n") { "• $it" }
        }
    }

    private fun copyLast() {
        val text = HistoryStore.last(this)
        if (text.isEmpty()) {
            Toast.makeText(this, "কপি করার মতো কিছু নেই", Toast.LENGTH_SHORT).show()
            return
        }
        val clipboard = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
        clipboard.setPrimaryClip(ClipData.newPlainText("KothaType", text))
        Toast.makeText(this, "📋 কপি হয়েছে: $text", Toast.LENGTH_SHORT).show()
    }

    /** Open system voice-input settings where offline speech language
     *  packs (বাংলা / English / हिन्दी) can be downloaded. */
    private fun openOfflineSpeechSettings() {
        val intents = listOf(
            Intent(AndroidSettings.ACTION_VOICE_INPUT_SETTINGS),
            Intent(AndroidSettings.ACTION_SETTINGS),
        )
        for (intent in intents) {
            try {
                startActivity(intent)
                Toast.makeText(this,
                    "Offline speech recognition-এ বাংলা/English/हिन्दी pack download করুন",
                    Toast.LENGTH_LONG).show()
                return
            } catch (_: Exception) { }
        }
    }

    private fun requestMic() {
        ActivityCompat.requestPermissions(
            this, arrayOf(Manifest.permission.RECORD_AUDIO), 1)
    }

    override fun onDestroy() {
        testRecognizer?.destroy(); testRecognizer = null
        translator.close()
        super.onDestroy()
    }
}
