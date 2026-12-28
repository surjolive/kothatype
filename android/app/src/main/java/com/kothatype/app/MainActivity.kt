package com.kothatype.app

import android.Manifest
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Bundle
import android.provider.Settings
import android.view.inputmethod.InputMethodManager
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat

/**
 * Setup screen: grant mic permission, enable the keyboard, pick it.
 * Also: translator model download, recent dictation history, copy-last.
 *
 * Developer: surjolive (https://github.com/surjolive)
 */
class MainActivity : AppCompatActivity() {

    private val translator = TranslatorEngine()
    private lateinit var historyView: TextView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL; setPadding(48, 48, 48, 48)
        }
        root.addView(TextView(this).apply {
            text = "KothaType — কথা বললেই type হবে\n" +
                "Developer: surjolive (github.com/surjolive)\n\n" +
                "যেকোনো app-এ (Messenger, browser, notes) text field-এ " +
                "KothaType keyboard চালু করে 🎤 চাপ দিয়ে বাংলা বা English " +
                "বললেই লেখা হয়ে যাবে। Normal mode-এ যা বলবেন, হুবহু " +
                "সেই ভাষাতেই লেখা হবে — অনুবাদ হবে না।\n\n" +
                "🌐 Translator আলাদা mode (default বন্ধ): keyboard-এর 🌐 " +
                "button চাপলে বাংলা বললে English লেখা হবে, English বললে " +
                "বাংলা। মুখেও বলতে পারেন: \"অনুবাদ চালু করো\"।\n\nসেটআপ:"
            textSize = 17f
        })
        root.addView(Button(this).apply {
            text = "১. Microphone permission দিন"
            setOnClickListener { requestMic() }
        })
        root.addView(Button(this).apply {
            text = "২. Keyboard enable করুন (Settings)"
            setOnClickListener {
                startActivity(Intent(Settings.ACTION_INPUT_METHOD_SETTINGS))
            }
        })
        root.addView(Button(this).apply {
            text = "৩. KothaType keyboard বেছে নিন"
            setOnClickListener {
                (getSystemService(INPUT_METHOD_SERVICE) as InputMethodManager)
                    .showInputMethodPicker()
            }
        })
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
            text = "📋 শেষ লেখাটা কপি করুন / Copy last"
            setOnClickListener { copyLast() }
        })
        historyView = TextView(this).apply { textSize = 15f }
        root.addView(historyView)
        root.addView(TextView(this).apply {
            text = "\nVoice command: \"মুছে ফেলো\" / \"delete last\", " +
                "\"কপি করো\" / \"copy last\", \"নতুন লাইন\" / \"new line\"। " +
                "যতিচিহ্ন: \"কমা\", \"দাঁড়ি\", \"comma\", \"full stop\"।\n\n" +
                "Privacy: কোনো API key লাগে না। Speech recognition " +
                "ফোনের Google speech service দিয়ে হয় (internet লাগতে পারে)। " +
                "Translator ফোনের ভিতরেই (ML Kit) অনুবাদ করে — লেখা বাইরে " +
                "যায় না। History শুধু এই ফোনেই থাকে।\n\n" +
                "Developer: surjolive — https://github.com/surjolive"
            textSize = 14f
        })
        setContentView(ScrollView(this).apply { addView(root) })
        if (ContextCompat.checkSelfPermission(this, Manifest.permission.RECORD_AUDIO)
            != PackageManager.PERMISSION_GRANTED) requestMic()
    }

    override fun onResume() {
        super.onResume()
        refreshHistory()
    }

    private fun refreshHistory() {
        val items = HistoryStore.load(this)
        historyView.text = if (items.isEmpty()) {
            "\n🕘 সাম্প্রতিক লেখা: এখনো কিছু নেই"
        } else {
            "\n🕘 সাম্প্রতিক লেখা (সর্বশেষ ${items.size}টা):\n" +
                items.joinToString("\n") { "• $it" }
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

    private fun requestMic() {
        ActivityCompat.requestPermissions(
            this, arrayOf(Manifest.permission.RECORD_AUDIO), 1)
    }

    override fun onDestroy() {
        translator.close()
        super.onDestroy()
    }
}
