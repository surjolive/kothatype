package com.kothatype.app

import android.Manifest
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.inputmethodservice.InputMethodService
import android.os.Bundle
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import android.graphics.Color
import android.media.AudioManager
import android.media.ToneGenerator
import android.os.Build
import android.os.VibrationEffect
import android.os.Vibrator
import android.view.Gravity
import android.view.KeyEvent
import android.view.View
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import androidx.core.content.ContextCompat

/**
 * KothaType keyboard: tap the mic, speak Bangla/English, and the recognized
 * text is committed into whatever text field is focused on screen, in any
 * app (Messenger, browser, notes...). This is a system-wide IME, not a
 * browser-only tool.
 *
 * Normal mode writes exactly what was said, in the language it was said --
 * never translated. Translator is a separate mode (🌐 button, OFF by
 * default): speak Bangla -> English text, or English -> Bangla text,
 * translated on-device with ML Kit.
 *
 * Voice commands: "delete last" / "মুছে ফেলো", "copy last" / "কপি করো",
 * "new line" / "নতুন লাইন", "অনুবাদ চালু/বন্ধ করো".
 *
 * Developer: surjolive (https://github.com/surjolive)
 */
class KothaTypeImeService : InputMethodService(), RecognitionListener {

    private var recognizer: SpeechRecognizer? = null
    private var listening = false
    private var mode = LanguageMode.AUTO
    private var translateMode = TranslateMode.OFF
    private val translator = TranslatorEngine()
    private var lastInserted: String = ""
    private var settings = Settings()
    private lateinit var status: TextView
    private lateinit var micButton: Button
    private lateinit var langButton: Button
    private lateinit var translateButton: Button

    override fun onCreateInputView(): View {
        // Re-read ⚙ Settings every time the keyboard opens.
        settings = AppSettings.load(this)
        mode = settings.defaultLanguage
        translateMode = settings.translatorDefault
        lastInserted = HistoryStore.last(this)
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(24, 16, 24, 16)
            if (settings.darkTheme) setBackgroundColor(Color.rgb(30, 30, 30))
        }
        status = TextView(this).apply {
            text = "🎤 চাপ দিয়ে বলুন — বাংলা বা English"
            gravity = Gravity.CENTER; textSize = 15f
            if (settings.darkTheme) setTextColor(Color.WHITE)
        }
        micButton = Button(this).apply {
            text = "🎤 বলুন / Speak"; textSize = 18f
            setOnClickListener { if (listening) stopListening() else startListening() }
        }
        val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        langButton = Button(this).apply {
            text = mode.label
            setOnClickListener { mode = mode.next(); text = mode.label }
        }
        val space = Button(this).apply {
            text = "␣"
            setOnClickListener { currentInputConnection?.commitText(" ", 1) }
        }
        val backspace = Button(this).apply {
            text = "⌫"
            setOnClickListener {
                currentInputConnection?.sendKeyEvent(
                    KeyEvent(KeyEvent.ACTION_DOWN, KeyEvent.KEYCODE_DEL))
                currentInputConnection?.sendKeyEvent(
                    KeyEvent(KeyEvent.ACTION_UP, KeyEvent.KEYCODE_DEL))
            }
        }
        val enter = Button(this).apply {
            text = "⏎"
            setOnClickListener {
                currentInputConnection?.sendKeyEvent(
                    KeyEvent(KeyEvent.ACTION_DOWN, KeyEvent.KEYCODE_ENTER))
                currentInputConnection?.sendKeyEvent(
                    KeyEvent(KeyEvent.ACTION_UP, KeyEvent.KEYCODE_ENTER))
            }
        }
        val switchIme = Button(this).apply {
            text = "⌨"
            setOnClickListener {
                if (android.os.Build.VERSION.SDK_INT >= 28) {
                    switchToNextInputMethod(false)
                } else {
                    val imm = getSystemService(INPUT_METHOD_SERVICE)
                        as android.view.inputmethod.InputMethodManager
                    imm.showInputMethodPicker()
                }
            }
        }
        listOf(langButton, space, backspace, enter, switchIme).forEach {
            row.addView(it, LinearLayout.LayoutParams(0,
                LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
        }
        val row2 = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        translateButton = Button(this).apply {
            text = translateMode.label
            setOnClickListener { cycleTranslateMode() }
        }
        val copyLast = Button(this).apply {
            text = "📋 শেষটা কপি"
            setOnClickListener { copyLastInserted() }
        }
        row2.addView(translateButton, LinearLayout.LayoutParams(0,
            LinearLayout.LayoutParams.WRAP_CONTENT, 2f))
        row2.addView(copyLast, LinearLayout.LayoutParams(0,
            LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
        root.addView(status); root.addView(micButton)
        root.addView(row); root.addView(row2)
        return root
    }

    private fun cycleTranslateMode() {
        translateMode = translateMode.next()
        translateButton.text = translateMode.label
        status.text = if (translateMode == TranslateMode.OFF) {
            "Translator বন্ধ — যা বলবেন, হুবহু তাই লেখা হবে"
        } else {
            "Translator চালু: ${translateMode.label} " +
                "(প্রথমবার model download-এ internet লাগবে)"
        }
        // Warm up the models as soon as a direction is chosen.
        val sample = if (translateMode == TranslateMode.HI_TO_BN) "मैं" else "আমি"
        resolveDirection(translateMode, sample)?.let { translator.downloadModels(it) }
        if (translateMode == TranslateMode.AUTO) {
            translator.downloadModels(TranslateDirection("en", "bn"))
        }
    }

    private fun copyLastInserted() {
        val text = lastInserted.ifEmpty { HistoryStore.last(this) }
        if (text.isEmpty()) {
            status.text = "কপি করার মতো কিছু নেই"
            return
        }
        val clipboard = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
        clipboard.setPrimaryClip(ClipData.newPlainText("KothaType", text))
        status.text = "📋 কপি হয়েছে: $text"
    }

    private fun startListening() {
        // The IME cannot request permission itself; without RECORD_AUDIO
        // SpeechRecognizer fails silently, so check first and tell the user.
        if (ContextCompat.checkSelfPermission(this, Manifest.permission.RECORD_AUDIO)
            != PackageManager.PERMISSION_GRANTED) {
            status.text = "❌ Microphone permission নেই। KothaType app খুলে " +
                "\"১. Microphone permission দিন\" চাপ দিয়ে Allow করুন, " +
                "তারপর এখানে আবার 🎤 চাপ দিন"
            return
        }
        if (!SpeechRecognizer.isRecognitionAvailable(this)) {
            status.text = "❌ এই ফোনে speech recognition পাওয়া যাচ্ছে না। " +
                "Google app install/update করে আবার চেষ্টা করুন"
            return
        }
        if (recognizer == null) {
            recognizer = SpeechRecognizer.createSpeechRecognizer(this)
            recognizer?.setRecognitionListener(this)
        }
        val intent = Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
            putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL,
                RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
            putExtra(RecognizerIntent.EXTRA_LANGUAGE, mode.localeTag)
            putExtra(RecognizerIntent.EXTRA_LANGUAGE_PREFERENCE, mode.localeTag)
            putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true)
            putExtra(RecognizerIntent.EXTRA_MAX_RESULTS, 1)
            // Offline voice setting: prefer on-device recognition when
            // a language pack is installed (bn/en/hi).
            putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE, settings.offlineVoice)
            putExtra(RecognizerIntent.EXTRA_CALLING_PACKAGE, packageName)
        }
        listening = true
        feedback()
        micButton.text = "🔴 শুনছি… থামাতে চাপ দিন"
        status.text = "বলুন (${mode.label})…"
        try {
            recognizer?.startListening(intent)
        } catch (e: Exception) {
            listening = false
            micButton.text = "🎤 বলুন / Speak"
            resetRecognizer()
            status.text = "❌ Voice চালু করা যায়নি (${e.message}) — আবার 🎤 চাপ দিন"
        }
    }

    /** Destroy and drop the recognizer so the next tap builds a fresh one. */
    private fun resetRecognizer() {
        try { recognizer?.destroy() } catch (_: Exception) { }
        recognizer = null
    }

    private fun feedback() {
        if (!settings.feedbackVibrationSound) return
        try {
            val vibrator = getSystemService(VIBRATOR_SERVICE) as Vibrator
            if (Build.VERSION.SDK_INT >= 26) {
                vibrator.vibrate(VibrationEffect.createOneShot(
                    60, VibrationEffect.DEFAULT_AMPLITUDE))
            } else {
                @Suppress("DEPRECATION") vibrator.vibrate(60)
            }
            ToneGenerator(AudioManager.STREAM_NOTIFICATION, 60)
                .startTone(ToneGenerator.TONE_PROP_BEEP, 120)
        } catch (_: Exception) { }
    }

    private fun stopListening() {
        feedback()
        recognizer?.stopListening()
        listening = false
        micButton.text = "🎤 বলুন / Speak"
    }

    private fun commitFinal(text: String, note: String? = null) {
        val ic = currentInputConnection ?: return
        val trimmed = text.trim()
        if (trimmed.isEmpty()) {
            status.text = "কিছু শোনা যায়নি, আবার চেষ্টা করুন"
            return
        }
        ic.commitText("$trimmed ", 1)
        lastInserted = trimmed
        if (settings.historyEnabled) HistoryStore.add(this, trimmed)
        status.text = if (note.isNullOrEmpty()) "✓ $trimmed" else "✓ $trimmed\n$note"
    }

    private fun handleCommand(command: VoiceCommand) {
        val ic = currentInputConnection
        when (command) {
            VoiceCommand.DELETE_LAST -> {
                if (lastInserted.isNotEmpty() && ic != null) {
                    // +1 for the trailing space added when it was committed.
                    ic.deleteSurroundingText(lastInserted.length + 1, 0)
                    status.text = "🗑 শেষ লেখাটা মুছে ফেলা হয়েছে"
                    lastInserted = ""
                } else {
                    status.text = "মোছার মতো কিছু নেই"
                }
            }
            VoiceCommand.COPY_LAST -> copyLastInserted()
            VoiceCommand.NEW_LINE -> {
                ic?.commitText("\n", 1); status.text = "↵ নতুন লাইন"
            }
            VoiceCommand.NEW_PARAGRAPH -> {
                ic?.commitText("\n\n", 1); status.text = "↵ নতুন প্যারা"
            }
            VoiceCommand.TRANSLATE_ON -> {
                if (translateMode == TranslateMode.OFF) {
                    translateMode = TranslateMode.AUTO
                    translateButton.text = translateMode.label
                    translator.downloadAllModels { _, _ -> }
                }
                status.text = "🌐 Translator চালু: ${translateMode.label}"
            }
            VoiceCommand.TRANSLATE_OFF -> {
                translateMode = TranslateMode.OFF
                translateButton.text = translateMode.label
                status.text = "🌐 Translator বন্ধ — যা বলবেন, হুবহু তাই লেখা হবে"
            }
        }
    }

    // --- RecognitionListener ---
    override fun onResults(results: Bundle?) {
        listening = false
        micButton.text = "🎤 বলুন / Speak"
        val text = results
            ?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)
            ?.firstOrNull()?.trim().orEmpty()
        currentInputConnection?.finishComposingText()
        if (text.isEmpty()) {
            status.text = "কিছু শোনা যায়নি, আবার চেষ্টা করুন"
            return
        }
        // Voice-open apps: "YouTube খোলো" / "open YouTube" launches the
        // app instead of typing. Only an exact open-pattern matches.
        parseOpenAppCommand(text)?.let { spoken ->
            val opened = launchAppByVoice(this, spoken)
            status.text = if (opened != null) "🚀 $opened খোলা হচ্ছে…"
                else "❌ \"$spoken\" নামে কোনো app পাওয়া যায়নি"
            return
        }
        parseVoiceCommand(text)?.let { handleCommand(it); return }
        val cleaned = cleanupText(text, settings.spokenPunctuation, settings.autoCapitalize)
        val direction = resolveDirection(translateMode, cleaned)
        if (direction == null) {
            // Normal dictation: exactly what was said, never translated.
            commitFinal(cleaned)
        } else {
            status.text = "🌐 অনুবাদ হচ্ছে…"
            translator.translate(cleaned, direction) { output, translated, note ->
                commitFinal(cleanupText(output, settings.spokenPunctuation, settings.autoCapitalize),
                    if (translated) "🌐 ${direction.source} → ${direction.target}" else note)
            }
        }
    }

    override fun onPartialResults(partialResults: Bundle?) {
        val text = partialResults
            ?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)
            ?.firstOrNull().orEmpty()
        if (text.isNotEmpty() && settings.showPartialResults) {
            status.text = "… $text"
            currentInputConnection?.setComposingText(text, 1)
        }
    }

    override fun onError(error: Int) {
        listening = false
        if (::micButton.isInitialized) micButton.text = "🎤 বলুন / Speak"
        currentInputConnection?.finishComposingText()
        // Auto-recover: a failed recognizer often stays busy/dead, so
        // destroy it; the next mic tap creates a fresh instance.
        resetRecognizer()
        if (::status.isInitialized) status.text =
            speechErrorMessage(error, settings.offlineVoice)
    }

    override fun onReadyForSpeech(params: Bundle?) {}
    override fun onBeginningOfSpeech() {}
    override fun onRmsChanged(rmsdB: Float) {}
    override fun onBufferReceived(buffer: ByteArray?) {}
    override fun onEndOfSpeech() {}
    override fun onEvent(eventType: Int, params: Bundle?) {}

    override fun onDestroy() {
        recognizer?.destroy(); recognizer = null
        translator.close()
        super.onDestroy()
    }
}
