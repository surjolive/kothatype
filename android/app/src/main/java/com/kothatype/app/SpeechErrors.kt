package com.kothatype.app

import android.speech.SpeechRecognizer

/**
 * Bangla message for each SpeechRecognizer error code, so the user sees
 * exactly why voice failed instead of a generic "Error (x)".
 *
 * Developer: surjolive (https://github.com/surjolive)
 */
fun speechErrorMessage(error: Int, offlineVoice: Boolean = false): String =
    baseSpeechErrorMessage(error) + if (offlineVoice && error in listOf(
        SpeechRecognizer.ERROR_NETWORK,
        SpeechRecognizer.ERROR_NETWORK_TIMEOUT,
        SpeechRecognizer.ERROR_LANGUAGE_UNAVAILABLE,
        SpeechRecognizer.ERROR_LANGUAGE_NOT_SUPPORTED,
        SpeechRecognizer.ERROR_SERVER,
    )) {
        "\nOffline voice চালু আছে — এই ভাষার offline pack ফোনে না থাকলে " +
            "KothaType app থেকে \"Offline language pack\" download করুন, " +
            "বা Settings-এ Offline voice বন্ধ করে internet দিয়ে বলুন"
    } else ""

private fun baseSpeechErrorMessage(error: Int): String = when (error) {
    SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS ->
        "🎤 Microphone permission নেই। KothaType app খুলে " +
            "\"১. Microphone permission দিন\" চাপ দিয়ে Allow করুন"
    SpeechRecognizer.ERROR_NO_MATCH ->
        "কিছু বোঝা যায়নি — কাছে এসে স্পষ্ট করে আবার বলুন"
    SpeechRecognizer.ERROR_SPEECH_TIMEOUT ->
        "কোনো কথা শোনা যায়নি — 🎤 চাপ দিয়েই বলা শুরু করুন"
    SpeechRecognizer.ERROR_NETWORK, SpeechRecognizer.ERROR_NETWORK_TIMEOUT ->
        "Internet সমস্যা — speech recognition-এ internet লাগে, " +
            "connection দেখে আবার চেষ্টা করুন"
    SpeechRecognizer.ERROR_AUDIO ->
        "Microphone-এ সমস্যা — অন্য app mic ব্যবহার করছে কিনা দেখুন, " +
            "তারপর আবার চেষ্টা করুন"
    SpeechRecognizer.ERROR_RECOGNIZER_BUSY ->
        "Voice service ব্যস্ত — একটু অপেক্ষা করে আবার 🎤 চাপ দিন"
    SpeechRecognizer.ERROR_SERVER ->
        "Google speech server-এ সমস্যা — একটু পরে আবার চেষ্টা করুন"
    SpeechRecognizer.ERROR_CLIENT ->
        "Voice চালু করা যায়নি — আবার 🎤 চাপ দিন"
    SpeechRecognizer.ERROR_LANGUAGE_NOT_SUPPORTED ->
        "এই ভাষা ফোনে নেই — ভাষা বদলে English দিয়ে চেষ্টা করুন"
    SpeechRecognizer.ERROR_LANGUAGE_UNAVAILABLE ->
        "ভাষার data ফোনে নেই — Google app-এ ভাষা download করুন " +
            "বা English দিয়ে চেষ্টা করুন"
    else -> "Voice error ($error) — আবার 🎤 চাপ দিয়ে চেষ্টা করুন"
}
