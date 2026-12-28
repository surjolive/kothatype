package com.kothatype.app

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Bundle
import android.provider.Settings
import android.view.inputmethod.InputMethodManager
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat

/** Setup screen: grant mic permission, enable the keyboard, pick it. */
class MainActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL; setPadding(48, 48, 48, 48)
        }
        root.addView(TextView(this).apply {
            text = "KothaType — কথা বললেই type হবে\n\n" +
                "যেকোনো app-এ (Messenger, browser, notes) text field-এ " +
                "KothaType keyboard চালু করে 🎤 চাপ দিয়ে বাংলা বা English " +
                "বললেই লেখা হয়ে যাবে।\n\nসেটআপ:"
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
        root.addView(TextView(this).apply {
            text = "\nPrivacy: কোনো API key লাগে না। Speech recognition " +
                "ফোনের Google speech service দিয়ে হয় (internet লাগতে পারে)। " +
                "KothaType নিজে আপনার লেখা কোথাও পাঠায় বা জমা রাখে না।"
            textSize = 14f
        })
        setContentView(root)
        if (ContextCompat.checkSelfPermission(this, Manifest.permission.RECORD_AUDIO)
            != PackageManager.PERMISSION_GRANTED) requestMic()
    }

    private fun requestMic() {
        ActivityCompat.requestPermissions(
            this, arrayOf(Manifest.permission.RECORD_AUDIO), 1)
    }
}
