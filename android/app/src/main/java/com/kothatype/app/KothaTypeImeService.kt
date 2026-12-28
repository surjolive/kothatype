package com.kothatype.app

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
 */
class KothaTypeImeService : InputMethodService(), RecognitionListener {

    private var recognizer: SpeechRecognizer? = null
    private var listening = false
    private var mode = LanguageMode.AUTO
    private lateinit var status: TextView
    private lateinit var micButton: Button
    private lateinit var langButton: Button

    override fun onCreateInputView(): View {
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
        root.addView(status); root.addView(micButton); root.addView(row)
        return root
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

    // --- RecognitionListener ---
    override fun onResults(results: Bundle?) {
        listening = false
        micButton.text = "🎤 বলুন / Speak"
        val text = results
            ?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)
            ?.firstOrNull()?.trim().orEmpty()
        val ic = currentInputConnection ?: return
        ic.finishComposingText()
        if (text.isNotEmpty()) {
            ic.commitText("$text ", 1)
            status.text = "✓ $text"
        } else status.text = "কিছু শোনা যায়নি, আবার চেষ্টা করুন"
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
        super.onDestroy()
    }
}
