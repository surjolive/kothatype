package com.kothatype.app

/** Dictation language. AUTO listens with the Bangla model, which also
 *  transcribes common English words; switch to ENGLISH for pure English.
 *  Cycle: বাংলা -> English -> हिन्दी -> Auto. */
enum class LanguageMode(val localeTag: String, val label: String) {
    BANGLA("bn-BD", "বাংলা"),
    ENGLISH("en-US", "English"),
    HINDI("hi-IN", "हिन्दी"),
    AUTO("bn-BD", "Auto");

    fun next(): LanguageMode = entries[(ordinal + 1) % entries.size]
}
