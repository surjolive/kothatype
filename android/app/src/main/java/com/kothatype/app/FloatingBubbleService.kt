package com.kothatype.app

import android.Manifest
import android.app.Service
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.graphics.PixelFormat
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.os.IBinder
import android.provider.Settings
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import android.view.Gravity
import android.view.MotionEvent
import android.view.WindowManager
import android.widget.TextView
import android.widget.Toast
import androidx.core.content.ContextCompat
import kotlin.math.abs

/**
 * Floating bubble (🫧): a small draggable 🎤 bubble that floats over other
 * apps (SYSTEM_ALERT_WINDOW overlay, granted by the user in Settings --
 * optional; the keyboard works without it).
 *
 *  - Tap: start/stop "bubble dictation" with SpeechRecognizer directly.
 *    There is no IME connection from an overlay, so the recognized text
 *    is copied to the clipboard (and saved to history) with a toast --
 *    the user pastes it wherever they are. Direct typing into the
 *    focused field stays the keyboard's job.
 *  - Drag: move the bubble anywhere on screen.
 *  - Long-press: open the KothaType app.
 *
 * Plain Service (no foreground service): it is started from MainActivity
 * while the app is in the foreground. If the overlay permission was never
 * granted or gets revoked, it stops itself with a Bangla explanation
 * instead of crashing.
 *
 * Developer: SURJO LIVE | Publisher: SURJO LIVE (github.com/surjolive)
 */
class FloatingBubbleService : Service(), RecognitionListener {

    private var windowManager: WindowManager? = null
    private var bubble: TextView? = null
    private var params: WindowManager.LayoutParams? = null
    private var recognizer: SpeechRecognizer? = null
    private var listening = false
    /** Stop tapped; waiting for the final result/error to arrive. */
    private var finishing = false

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onCreate() {
        super.onCreate()
        if (!Settings.canDrawOverlays(this)) {
            toast("🫧 Bubble permission নেই — KothaType app থেকে " +
                "\"Floating bubble permission\" দিয়ে Allow করুন")
            stopSelf()
            return
        }
        if (!showBubble()) {
            stopSelf()
            return
        }
        isRunning = true
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (bubble == null && !showBubble()) {
            stopSelf()
            return START_NOT_STICKY
        }
        isRunning = true
        // Keep the bubble if Android kills/restarts the service.
        return START_STICKY
    }

    override fun onDestroy() {
        isRunning = false
        listening = false
        finishing = false
        try { recognizer?.destroy() } catch (_: Exception) { }
        recognizer = null
        bubble?.let { view ->
            try { windowManager?.removeView(view) } catch (_: Exception) { }
        }
        bubble = null
        super.onDestroy()
    }

    // --- Bubble window ---
    private fun showBubble(): Boolean {
        if (bubble != null) return true
        if (!Settings.canDrawOverlays(this)) return false
        val size = (64 * resources.displayMetrics.density).toInt()
        val view = TextView(this).apply {
            gravity = Gravity.CENTER
            textSize = 13f
            setTextColor(Color.WHITE)
            contentDescription =
                "KothaType floating bubble. Tap kore bolun, lekha copy hobe. " +
                "Long-press korle app khulbe."
        }
        val layoutParams = WindowManager.LayoutParams(
            size, size,
            // minSdk 26, so the overlay window type is always available.
            WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
                WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,
            PixelFormat.TRANSLUCENT,
        ).apply {
            gravity = Gravity.TOP or Gravity.START
            x = 24
            y = (160 * resources.displayMetrics.density).toInt()
        }
        attachTouch(view, layoutParams)
        return try {
            val wm = getSystemService(WINDOW_SERVICE) as WindowManager
            wm.addView(view, layoutParams)
            windowManager = wm
            bubble = view
            params = layoutParams
            updateBubble()
            true
        } catch (e: Exception) {
            // Permission revoked between the check and addView, etc.
            toast("🫧 Bubble দেখানো যায়নি — permission আবার দিয়ে চেষ্টা করুন")
            false
        }
    }

    /** Drag to move; a short still touch is a tap; a long still touch
     *  opens the app. */
    private fun attachTouch(view: TextView, layoutParams: WindowManager.LayoutParams) {
        var downRawX = 0f
        var downRawY = 0f
        var startX = 0
        var startY = 0
        var downAt = 0L
        var dragged = false
        val slop = 12 * resources.displayMetrics.density
        view.setOnTouchListener { _, event ->
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    downRawX = event.rawX; downRawY = event.rawY
                    startX = layoutParams.x; startY = layoutParams.y
                    downAt = System.currentTimeMillis()
                    dragged = false
                    true
                }
                MotionEvent.ACTION_MOVE -> {
                    val dx = event.rawX - downRawX
                    val dy = event.rawY - downRawY
                    if (abs(dx) > slop || abs(dy) > slop) dragged = true
                    if (dragged) {
                        layoutParams.x = startX + dx.toInt()
                        layoutParams.y = startY + dy.toInt()
                        try {
                            windowManager?.updateViewLayout(view, layoutParams)
                        } catch (_: Exception) { }
                    }
                    true
                }
                MotionEvent.ACTION_UP -> {
                    if (!dragged) {
                        if (System.currentTimeMillis() - downAt >= LONG_PRESS_MS) {
                            openApp()
                        } else {
                            toggleDictation()
                        }
                    }
                    true
                }
                MotionEvent.ACTION_CANCEL -> true
                else -> false
            }
        }
    }

    private fun updateBubble() {
        val view = bubble ?: return
        view.text = when {
            finishing -> "⏳\n…"
            listening -> "🔴\nON"
            else -> "🎤\nOFF"
        }
        view.background = GradientDrawable().apply {
            shape = GradientDrawable.OVAL
            setColor(
                when {
                    finishing -> Color.rgb(230, 145, 0)   // orange: finishing
                    listening -> Color.rgb(207, 34, 46)   // red: listening
                    else -> Color.rgb(46, 160, 67)        // green: ready/OFF
                })
            setStroke(3, Color.WHITE)
        }
    }

    private fun openApp() {
        try {
            startActivity(Intent(this, MainActivity::class.java).apply {
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            })
        } catch (_: Exception) {
            toast("KothaType app খোলা যায়নি")
        }
    }

    // --- Bubble dictation: SpeechRecognizer -> clipboard + history ---
    private fun toggleDictation() {
        when {
            finishing -> toast("⏳ একটু অপেক্ষা করুন, লেখা তৈরি হচ্ছে…")
            listening -> {
                finishing = true
                updateBubble()
                try { recognizer?.stopListening() } catch (_: Exception) {
                    endDictation()
                }
            }
            else -> startDictation()
        }
    }

    private fun startDictation() {
        if (ContextCompat.checkSelfPermission(this, Manifest.permission.RECORD_AUDIO)
            != PackageManager.PERMISSION_GRANTED) {
            toast("🎤 Microphone permission নেই — app খুলে ধাপ ১-এ Allow করুন")
            openApp()
            return
        }
        if (!SpeechRecognizer.isRecognitionAvailable(this)) {
            toast("❌ এই ফোনে speech recognition পাওয়া যাচ্ছে না — " +
                "Google app update করে আবার চেষ্টা করুন")
            return
        }
        val settings = AppSettings.load(this)
        try { recognizer?.destroy() } catch (_: Exception) { }
        recognizer = SpeechRecognizer.createSpeechRecognizer(this)
        recognizer?.setRecognitionListener(this)
        val intent = Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
            putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL,
                RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
            putExtra(RecognizerIntent.EXTRA_LANGUAGE, settings.defaultLanguage.localeTag)
            putExtra(RecognizerIntent.EXTRA_LANGUAGE_PREFERENCE,
                settings.defaultLanguage.localeTag)
            putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE, settings.offlineVoice)
            putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true)
            putExtra(RecognizerIntent.EXTRA_MAX_RESULTS, 1)
            putExtra(RecognizerIntent.EXTRA_CALLING_PACKAGE, packageName)
        }
        listening = true
        finishing = false
        updateBubble()
        toast("🔴 শুনছি… বলুন, থামাতে bubble-এ আবার tap করুন")
        try {
            recognizer?.startListening(intent)
        } catch (e: Exception) {
            endDictation()
            toast("❌ Voice চালু করা যায়নি — আবার tap করুন")
        }
    }

    private fun endDictation() {
        listening = false
        finishing = false
        try { recognizer?.destroy() } catch (_: Exception) { }
        recognizer = null
        updateBubble()
    }

    override fun onResults(results: Bundle?) {
        val raw = results
            ?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)
            ?.firstOrNull()?.trim().orEmpty()
        endDictation()
        if (raw.isEmpty()) {
            toast("কিছু শোনা যায়নি — bubble tap করে আবার বলুন")
            return
        }
        // Same voice-open shortcut as the keyboard: "YouTube খোলো".
        parseOpenAppCommand(raw)?.let { spoken ->
            val opened = launchAppByVoice(this, spoken)
            toast(if (opened != null) "🚀 $opened খোলা হচ্ছে…"
                else "❌ \"$spoken\" নামে কোনো app পাওয়া যায়নি")
            return
        }
        val settings = AppSettings.load(this)
        val text = cleanupText(raw, settings.spokenPunctuation, settings.autoCapitalize)
        if (text.isEmpty()) {
            toast("কিছু শোনা যায়নি — bubble tap করে আবার বলুন")
            return
        }
        val clipboard = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
        clipboard.setPrimaryClip(ClipData.newPlainText("KothaType", text))
        if (settings.historyEnabled) HistoryStore.add(this, text)
        toast("📋 কপি হয়েছে — যেখানে লিখবেন সেখানে paste করুন:\n$text", long = true)
    }

    override fun onError(error: Int) {
        val offline = AppSettings.load(this).offlineVoice
        endDictation()
        // A stop-tap with no speech often lands here; the Bangla message
        // from SpeechErrors explains exactly what to do next.
        toast("❌ ${speechErrorMessage(error, offline)}", long = true)
    }

    override fun onPartialResults(partialResults: Bundle?) {
        // Bubble is too small for live text; the toast on result shows it.
    }

    override fun onReadyForSpeech(params: Bundle?) {}
    override fun onBeginningOfSpeech() {}
    override fun onRmsChanged(rmsdB: Float) {}
    override fun onBufferReceived(buffer: ByteArray?) {}
    override fun onEndOfSpeech() {}
    override fun onEvent(eventType: Int, params: Bundle?) {}

    private fun toast(message: String, long: Boolean = false) {
        Toast.makeText(this, message,
            if (long) Toast.LENGTH_LONG else Toast.LENGTH_SHORT).show()
    }

    companion object {
        private const val LONG_PRESS_MS = 500L

        /** True while the bubble is on screen (MainActivity toggle label). */
        @Volatile var isRunning: Boolean = false
            private set

        fun canDrawOverlays(context: Context): Boolean =
            Settings.canDrawOverlays(context)

        /** Start the bubble. Returns false (and does nothing) when the
         *  overlay permission has not been granted yet. */
        fun start(context: Context): Boolean {
            if (!Settings.canDrawOverlays(context)) return false
            context.startService(Intent(context, FloatingBubbleService::class.java))
            return true
        }

        fun stop(context: Context) {
            context.stopService(Intent(context, FloatingBubbleService::class.java))
            isRunning = false
        }
    }
}
