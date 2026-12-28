package com.kothatype.app

import com.google.mlkit.common.model.DownloadConditions
import com.google.mlkit.common.model.RemoteModelManager
import com.google.mlkit.nl.translate.TranslateLanguage
import com.google.mlkit.nl.translate.TranslateRemoteModel
import com.google.mlkit.nl.translate.Translation
import com.google.mlkit.nl.translate.Translator
import com.google.mlkit.nl.translate.TranslatorOptions

/**
 * On-device Bangla <-> English / Bangla <-> Hindi translation (ML Kit).
 * Free, no API key. The bn/en language models (~30 MB each) download once
 * (internet needed that first time); after that translation works offline
 * on the phone and the text never leaves the device.
 *
 * Every path is failure-safe: if a model is not downloaded yet, or
 * translation fails, the caller inserts the original text and shows a
 * status note. Nothing here can crash dictation.
 */
class TranslatorEngine {

    private val translators = mutableMapOf<TranslateDirection, Translator>()

    private fun languageOf(code: String): String = when (code) {
        "bn" -> TranslateLanguage.BENGALI
        "hi" -> TranslateLanguage.HINDI
        else -> TranslateLanguage.ENGLISH
    }

    private fun translatorFor(direction: TranslateDirection): Translator =
        translators.getOrPut(direction) {
            Translation.getClient(
                TranslatorOptions.Builder()
                    .setSourceLanguage(languageOf(direction.source))
                    .setTargetLanguage(languageOf(direction.target))
                    .build()
            )
        }

    /** True when both models for this direction are already on the phone. */
    fun isReady(direction: TranslateDirection, callback: (Boolean) -> Unit) {
        val manager = RemoteModelManager.getInstance()
        val source = TranslateRemoteModel.Builder(languageOf(direction.source)).build()
        val target = TranslateRemoteModel.Builder(languageOf(direction.target)).build()
        manager.isModelDownloaded(source)
            .addOnSuccessListener { sourceReady ->
                if (!sourceReady) {
                    callback(false)
                } else {
                    manager.isModelDownloaded(target)
                        .addOnSuccessListener { callback(it) }
                        .addOnFailureListener { callback(false) }
                }
            }
            .addOnFailureListener { callback(false) }
    }

    /** Download the models for a direction in the background. */
    fun downloadModels(direction: TranslateDirection,
                       callback: (Boolean, String?) -> Unit = { _, _ -> }) {
        translatorFor(direction)
            .downloadModelIfNeeded(DownloadConditions.Builder().build())
            .addOnSuccessListener { callback(true, null) }
            .addOnFailureListener { callback(false, it.message) }
    }

    /** Download all directions (bn<->en, bn<->hi), e.g. from setup. */
    fun downloadAllModels(callback: (Boolean, String?) -> Unit) {
        val directions = listOf(
            TranslateDirection("bn", "en"), TranslateDirection("en", "bn"),
            TranslateDirection("bn", "hi"), TranslateDirection("hi", "bn"),
        )
        fun next(index: Int) {
            if (index >= directions.size) { callback(true, null); return }
            downloadModels(directions[index]) { ok, err ->
                if (!ok) callback(false, err) else next(index + 1)
            }
        }
        next(0)
    }

    /**
     * Translate if the models are ready. Callback gets
     * (textToInsert, wasTranslated, note). When models are missing the
     * download is kicked off and the original text is returned at once,
     * so the user is never left waiting mid-dictation.
     */
    fun translate(text: String, direction: TranslateDirection,
                  callback: (String, Boolean, String?) -> Unit) {
        isReady(direction) { ready ->
            if (!ready) {
                downloadModels(direction)
                callback(text, false,
                    "Translator model download হচ্ছে — এবার মূল লেখাটাই দেওয়া হলো, " +
                    "পরেরবার থেকে অনুবাদ হবে (প্রথমবার internet লাগে)")
                return@isReady
            }
            translatorFor(direction).translate(text)
                .addOnSuccessListener { translated ->
                    if (translated.isNotBlank()) {
                        callback(translated, true, null)
                    } else {
                        callback(text, false, "অনুবাদ খালি এসেছে — মূল লেখাটাই দেওয়া হলো")
                    }
                }
                .addOnFailureListener {
                    callback(text, false,
                        "অনুবাদ হয়নি (${it.message}) — মূল লেখাটাই দেওয়া হলো")
                }
        }
    }

    fun close() {
        translators.values.forEach { it.close() }
        translators.clear()
    }
}
