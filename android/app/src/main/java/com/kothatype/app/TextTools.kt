package com.kothatype.app

/**
 * Pure text logic (unit-tested): translator mode/direction, spoken
 * punctuation, voice commands, cleanup. No Android dependencies here.
 *
 * Translator is a SEPARATE mode, OFF by default: normal dictation writes
 * exactly what was said, in the language it was said. Translation only
 * happens when the user explicitly selects a translate mode (🌐 button)
 * or says "অনুবাদ চালু করো" / "translate mode on".
 */
enum class TranslateMode(val label: String) {
    OFF("🌐 Translator: Off"),
    BN_TO_EN("🌐 বাংলা → English"),
    EN_TO_BN("🌐 English → বাংলা"),
    BN_TO_HI("🌐 বাংলা → हिन्दी"),
    HI_TO_BN("🌐 हिन्दी → বাংলা"),
    AUTO("🌐 Auto ⇄");

    fun next(): TranslateMode = entries[(ordinal + 1) % entries.size]
}

/** (source, target) ML Kit language codes: "bn" / "en" / "hi". */
data class TranslateDirection(val source: String, val target: String)

fun detectScript(text: String): String {
    val bn = text.any { it in '\u0980'..'\u09FF' }
    val hi = text.any { it in '\u0900'..'\u097F' }
    val en = text.any { it in 'A'..'Z' || it in 'a'..'z' }
    return when {
        listOf(bn, hi, en).count { it } > 1 -> "mixed"
        bn -> "bn"
        hi -> "hi"
        en -> "en"
        else -> "none"
    }
}

fun resolveDirection(mode: TranslateMode, text: String): TranslateDirection? =
    when (mode) {
        TranslateMode.OFF -> null
        TranslateMode.BN_TO_EN -> TranslateDirection("bn", "en")
        TranslateMode.EN_TO_BN -> TranslateDirection("en", "bn")
        TranslateMode.BN_TO_HI -> TranslateDirection("bn", "hi")
        TranslateMode.HI_TO_BN -> TranslateDirection("hi", "bn")
        TranslateMode.AUTO -> when (detectScript(text)) {
            "bn" -> TranslateDirection("bn", "en")
            "en" -> TranslateDirection("en", "bn")
            "hi" -> TranslateDirection("hi", "bn")
            "mixed" -> {
                val bn = text.count { it in '\u0980'..'\u09FF' }
                val hi = text.count { it in '\u0900'..'\u097F' }
                val en = text.count { it in 'A'..'Z' || it in 'a'..'z' }
                when (maxOf(bn, hi, en)) {
                    bn -> TranslateDirection("bn", "en")
                    hi -> TranslateDirection("hi", "bn")
                    else -> TranslateDirection("en", "bn")
                }
            }
            else -> null
        }
    }

private val PUNCT = listOf(
    Regex("""\b(full stop|period)\b""", RegexOption.IGNORE_CASE) to ".",
    Regex("""\bcomma\b""", RegexOption.IGNORE_CASE) to ",",
    Regex("""\bquestion mark\b""", RegexOption.IGNORE_CASE) to "?",
    Regex("""\bexclamation mark\b""", RegexOption.IGNORE_CASE) to "!",
    Regex("""\bnew line\b""", RegexOption.IGNORE_CASE) to "\n",
    Regex("দাঁড়ি") to "।",
    Regex("কমা") to ",",
    Regex("""প্রশ্নবোধক( চিহ্ন)?""") to "?",
    Regex("নতুন লাইন") to "\n",
    Regex("पूर्ण विराम") to "।",
    Regex("फुल स्टॉप") to ".",
    Regex("कॉमा") to ",",
    Regex("प्रश्न चिह्न") to "?",
    Regex("नई लाइन") to "\n",
)

fun applySpokenPunctuation(text: String): String {
    var result = text
    for ((pattern, symbol) in PUNCT) result = pattern.replace(result, symbol)
    return result
}

/**
 * Auto-capitalization + spacing tidy. Capitalizes English sentence starts
 * and the pronoun "I"; Bangla has no letter case and passes through apart
 * from spacing. Never adds punctuation the user did not say.
 */
fun cleanupText(
    text: String,
    spokenPunctuation: Boolean = true,
    autoCapitalize: Boolean = true,
): String {
    var result = if (spokenPunctuation) applySpokenPunctuation(text) else text
    result = result.replace(Regex("""[ \t]+"""), " ")
    result = result.replace(Regex(""" +([,.!?।])"""), "$1")
    result = result.replace(Regex("""\n +"""), "\n")
    if (autoCapitalize) {
        result = result.replace(Regex("""\bi\b"""), "I")
        result = Regex("""(^|[.!?।]\s+|\n\s*)([a-z])""").replace(result) {
            it.groupValues[1] + it.groupValues[2].uppercase()
        }
    }
    result = result.replace(Regex("""([,.!?।])(?=[A-Za-z\u0980-\u09FF\u0900-\u097F])"""), "$1 ")
    return result.trim()
}

enum class VoiceCommand {
    DELETE_LAST, COPY_LAST, NEW_LINE, NEW_PARAGRAPH, TRANSLATE_ON, TRANSLATE_OFF
}

private val COMMANDS = mapOf(
    "delete last" to VoiceCommand.DELETE_LAST,
    "delete that" to VoiceCommand.DELETE_LAST,
    "undo" to VoiceCommand.DELETE_LAST,
    "মুছে ফেলো" to VoiceCommand.DELETE_LAST,
    "মুছে দাও" to VoiceCommand.DELETE_LAST,
    "শেষটা মুছো" to VoiceCommand.DELETE_LAST,
    "শেষটা মুছে ফেলো" to VoiceCommand.DELETE_LAST,
    "copy last" to VoiceCommand.COPY_LAST,
    "copy that" to VoiceCommand.COPY_LAST,
    "কপি করো" to VoiceCommand.COPY_LAST,
    "কপি করে দাও" to VoiceCommand.COPY_LAST,
    "new line" to VoiceCommand.NEW_LINE,
    "নতুন লাইন" to VoiceCommand.NEW_LINE,
    "new paragraph" to VoiceCommand.NEW_PARAGRAPH,
    "নতুন প্যারা" to VoiceCommand.NEW_PARAGRAPH,
    "translate mode on" to VoiceCommand.TRANSLATE_ON,
    "translator on" to VoiceCommand.TRANSLATE_ON,
    "অনুবাদ চালু করো" to VoiceCommand.TRANSLATE_ON,
    "ট্রান্সলেটর চালু করো" to VoiceCommand.TRANSLATE_ON,
    "translate mode off" to VoiceCommand.TRANSLATE_OFF,
    "translator off" to VoiceCommand.TRANSLATE_OFF,
    "অনুবাদ বন্ধ করো" to VoiceCommand.TRANSLATE_OFF,
    "ট্রান্সলেটর বন্ধ করো" to VoiceCommand.TRANSLATE_OFF,
    // Hindi commands
    "मिटा दो" to VoiceCommand.DELETE_LAST,
    "आखिरी मिटाओ" to VoiceCommand.DELETE_LAST,
    "कॉपी करो" to VoiceCommand.COPY_LAST,
    "कॉपी कर दो" to VoiceCommand.COPY_LAST,
    "नई लाइन" to VoiceCommand.NEW_LINE,
    "नया पैराग्राफ" to VoiceCommand.NEW_PARAGRAPH,
    "अनुवाद चालू करो" to VoiceCommand.TRANSLATE_ON,
    "अनुवाद बंद करो" to VoiceCommand.TRANSLATE_OFF,
)

/** A command only when the WHOLE utterance is the command, so normal
 *  sentences containing these words are dictated, never eaten. */
fun parseVoiceCommand(text: String): VoiceCommand? {
    val cleaned = text.trim().lowercase()
        .replace(Regex("""[.!?।,\s]+$"""), "")
        .replace(Regex("""\s+"""), " ")
    return COMMANDS[cleaned]
}
