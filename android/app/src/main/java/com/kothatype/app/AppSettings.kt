package com.kothatype.app

import android.content.Context

/**
 * Persisted user settings (SharedPreferences "kothatype_settings").
 * The IME re-reads them every time the keyboard opens, so changes in
 * the ⚙ Settings section take effect immediately.
 *
 * Developer: surjolive (https://github.com/surjolive)
 */
data class Settings(
    val defaultLanguage: LanguageMode = LanguageMode.AUTO,
    val translatorDefault: TranslateMode = TranslateMode.OFF,
    val autoUpdateCheck: Boolean = true,
    val historyEnabled: Boolean = true,
    val spokenPunctuation: Boolean = true,
    val autoCapitalize: Boolean = true,
    val feedbackVibrationSound: Boolean = true,
    val darkTheme: Boolean = false,
    val showPartialResults: Boolean = true,
    /** Prefer on-device (offline) speech recognition when a language
     *  pack is installed; falls back with a Bangla hint otherwise. */
    val offlineVoice: Boolean = true,
)

object AppSettings {
    private const val PREFS = "kothatype_settings"

    fun load(context: Context): Settings {
        val p = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        return Settings(
            defaultLanguage = runCatching {
                LanguageMode.valueOf(p.getString("default_language", "") ?: "")
            }.getOrDefault(LanguageMode.AUTO),
            translatorDefault = runCatching {
                TranslateMode.valueOf(p.getString("translator_default", "") ?: "")
            }.getOrDefault(TranslateMode.OFF),
            autoUpdateCheck = p.getBoolean("auto_update_check", true),
            historyEnabled = p.getBoolean("history_enabled", true),
            spokenPunctuation = p.getBoolean("spoken_punctuation", true),
            autoCapitalize = p.getBoolean("auto_capitalize", true),
            feedbackVibrationSound = p.getBoolean("feedback_vibration_sound", true),
            darkTheme = p.getBoolean("dark_theme", false),
            showPartialResults = p.getBoolean("show_partial_results", true),
            offlineVoice = p.getBoolean("offline_voice", true),
        )
    }

    fun save(context: Context, s: Settings) {
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit()
            .putString("default_language", s.defaultLanguage.name)
            .putString("translator_default", s.translatorDefault.name)
            .putBoolean("auto_update_check", s.autoUpdateCheck)
            .putBoolean("history_enabled", s.historyEnabled)
            .putBoolean("spoken_punctuation", s.spokenPunctuation)
            .putBoolean("auto_capitalize", s.autoCapitalize)
            .putBoolean("feedback_vibration_sound", s.feedbackVibrationSound)
            .putBoolean("dark_theme", s.darkTheme)
            .putBoolean("show_partial_results", s.showPartialResults)
            .putBoolean("offline_voice", s.offlineVoice)
            .apply()
    }
}
