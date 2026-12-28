package com.kothatype.app

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject

/**
 * Recent dictation history: last [MAX_ITEMS] inserted texts, stored only
 * in this app's private SharedPreferences on the phone. Nothing is
 * uploaded. Powers "copy last" and the history list in MainActivity.
 */
object HistoryStore {
    private const val PREFS = "kothatype_history"
    private const val KEY = "items"
    const val MAX_ITEMS = 20

    fun load(context: Context): List<String> {
        val raw = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            .getString(KEY, "[]") ?: "[]"
        return try {
            val array = JSONArray(raw)
            (0 until array.length()).mapNotNull {
                array.optJSONObject(it)?.optString("text")?.takeIf { t -> t.isNotEmpty() }
            }
        } catch (e: Exception) {
            emptyList()
        }
    }

    fun add(context: Context, text: String) {
        val trimmed = text.trim()
        if (trimmed.isEmpty()) return
        val items = load(context).toMutableList()
        if (items.firstOrNull() == trimmed) return
        items.add(0, trimmed)
        val kept = items.take(MAX_ITEMS)
        val array = JSONArray()
        kept.forEach {
            array.put(JSONObject().put("text", it)
                .put("time", System.currentTimeMillis()))
        }
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            .edit().putString(KEY, array.toString()).apply()
    }

    fun last(context: Context): String = load(context).firstOrNull().orEmpty()

    fun clear(context: Context) {
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            .edit().remove(KEY).apply()
    }
}
