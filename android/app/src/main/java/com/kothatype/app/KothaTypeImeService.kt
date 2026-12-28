package com.kothatype.app

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.inputmethodservice.InputMethodService
import android.os.Bundle
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import android.view.Gravity
import android.view.KeyEvent
import android.view.View
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView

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
    private lateinit var status: TextView
    private lateinit var micButton: Button
    private lateinit var langButton: Button
    private lateinit var translateButton: Button

    override fun onCreateInputView(): View {
        lastInserted = HistoryStore.last(this)
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(24, 16, 24, 16)
        }
        status = TextView(this).apply {
            text = "🎤 চাপ দিয়ে বলুন — বাংলা বা English"
            gravity = Gravity.CENTER; textSize = 15f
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
        resolveDirection(translateMode, "আমি")?.let { translator.downloadModels(it) }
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
        if (!SpeechRecognizer.isRecognitionAvailable(this)) {
            status.text = "এই ফোনে speech recognition নেই (Google app লাগবে)"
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
            putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE, false)
        }
        listening = true
        micButton.text = "🔴 শুনছি… থামাতে চাপ দিন"
        status.text = "বলুন (${mode.label})…"
        recognizer?.startListening(intent)
    }

    private fun stopListening() {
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
        HistoryStore.add(this, trimmed)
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
        parseVoiceCommand(text)?.let { handleCommand(it); return }
        val cleaned = cleanupText(text)
        val direction = resolveDirection(translateMode, cleaned)
        if (direction == null) {
            // Normal dictation: exactly what was said, never translated.
            commitFinal(cleaned)
        } else {
            status.text = "🌐 অনুবাদ হচ্ছে…"
            translator.translate(cleaned, direction) { output, translated, note ->
                commitFinal(cleanupText(output),
                    if (translated) "🌐 ${direction.source} → ${direction.target}" else note)
            }
        }
    }

    override fun onPartialResults(partialResults: Bundle?) {
        val text = partialResults
            ?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)
            ?.firstOrNull().orEmpty()
        if (text.isNotEmpty()) {
            status.text = "… $text"
            currentInputConnection?.setComposingText(text, 1)
        }
    }

    override fun onError(error: Int) {
        listening = false
        micButton.text = "🎤 বলুন / Speak"
        currentInputConnection?.finishComposingText()
        status.text = when (error) {
            SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS ->
                "Microphone permission দিন: KothaType app খুলুন"
            SpeechRecognizer.ERROR_NO_MATCH, SpeechRecognizer.ERROR_SPEECH_TIMEOUT ->
                "কিছু শোনা যায়নি, আবার চেষ্টা করুন"
            SpeechRecognizer.ERROR_NETWORK, SpeechRecognizer.ERROR_NETWORK_TIMEOUT ->
                "Internet লাগবে speech recognition-এর জন্য"
            else -> "Error ($error), আবার চেষ্টা করুন"
        }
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
