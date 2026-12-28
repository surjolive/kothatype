package com.kothatype.app

import android.content.Context
import android.content.Intent

/**
 * Voice-open apps: saying the WHOLE utterance "YouTube খোলো" /
 * "ইউটিউব খোলো" / "open YouTube" / "YouTube खोलो" launches that app.
 * Normal dictation is never eaten: only an exact open-pattern matches.
 *
 * App discovery uses the launcher intent declared in <queries> in the
 * manifest (no QUERY_ALL_PACKAGES permission needed).
 *
 * Developer: surjolive (https://github.com/surjolive)
 */

/** Bangla/Hindi spoken names -> the English label apps usually carry. */
val APP_ALIASES: Map<String, String> = mapOf(
    "ইউটিউব" to "youtube", "यूट्यूब" to "youtube",
    "ফেসবুক" to "facebook", "फेसबुक" to "facebook",
    "হোয়াটসঅ্যাপ" to "whatsapp", "হোয়াটস অ্যাপ" to "whatsapp",
    "व्हाट्सएप" to "whatsapp", "वाट्सएप" to "whatsapp",
    "মেসেঞ্জার" to "messenger", "मैसेंजर" to "messenger",
    "টিকটক" to "tiktok", "টিক টক" to "tiktok", "टिकटॉक" to "tiktok",
    "ডিসকর্ড" to "discord", "डिस्कॉर्ड" to "discord",
    "ক্রোম" to "chrome", "क्रोम" to "chrome",
    "ক্যামেরা" to "camera", "कैमरा" to "camera",
    "গ্যালারি" to "gallery", "गैलरी" to "gallery", "ফটোস" to "photos",
    "সেটিংস" to "settings", "সেটিং" to "settings", "सेटिंग्स" to "settings",
    "ফ্রি ফায়ার" to "free fire", "ফ্রিফায়ার" to "free fire",
    "फ्री फायर" to "free fire",
    "ইনস্টাগ্রাম" to "instagram", "इंस्टाग्राम" to "instagram",
    "টেলিগ্রাম" to "telegram", "टेलीग्राम" to "telegram",
    "জিমেইল" to "gmail", "মেইল" to "gmail", "जीमेल" to "gmail",
    "ম্যাপস" to "maps", "মানচিত্র" to "maps", "मैप्स" to "maps",
    "ঘড়ি" to "clock", "অ্যালার্ম" to "clock", "घड़ी" to "clock",
    "ক্যালকুলেটর" to "calculator", "कैलकुलेटर" to "calculator",
    "ফোন" to "phone", "কল" to "phone", "फोन" to "phone",
    "মেসেজ" to "messages", "संदेश" to "messages",
    "প্লে স্টোর" to "play store", "প্লেস্টোর" to "play store",
    "प्ले स्टोर" to "play store",
    "গুগল" to "google", "गूगल" to "google",
    "নোটস" to "notes", "নোট" to "notes", "नोट्स" to "notes",
    "ফাইলস" to "files", "ফাইল" to "files", "फ़ाइल" to "files",
    "মিউজিক" to "music", "গান" to "music", "संगीत" to "music",
    "ভিডিও" to "videos", "वीडियो" to "videos",
    "বিকাশ" to "bkash", "নগদ" to "nagad",
    "ইমো" to "imo", "ভাইবার" to "viber",
    "স্ন্যাপচ্যাট" to "snapchat", "টুইটার" to "twitter",
    "কথাটাইপ" to "kothatype",
)

private val OPEN_SUFFIXES = listOf(
    "খোলো", "খুলো", "খুলুন", "খুলে দাও", "চালু করো", "ওপেন করো",
    "खोलो", "खोलिए", "खोल दो", "चालू करो",
    "open karo", "open koro", "open",
)
private val OPEN_PREFIXES = listOf(
    "open", "launch", "খোলো", "খুলো", "खोलो",
)

/**
 * If the whole utterance is an open-app command, returns the spoken app
 * name; otherwise null (normal dictation).
 *   "YouTube খোলো" -> "youtube"   "ইউটিউব খোলো" -> "ইউটিউব"
 *   "open WhatsApp" -> "whatsapp"  "कैमरा खोलो" -> "कैमरा"
 */
fun parseOpenAppCommand(text: String): String? {
    val cleaned = text.trim().lowercase()
        .replace(Regex("""[.!?।,\s]+$"""), "")
        .replace(Regex("""\s+"""), " ")
    if (cleaned.isEmpty()) return null
    for (suffix in OPEN_SUFFIXES.sortedByDescending { it.length }) {
        if (cleaned.endsWith(" $suffix")) {
            val name = cleaned.removeSuffix(" $suffix").trim()
            if (name.isNotEmpty() && name.split(" ").size <= 4) return name
        }
    }
    for (prefix in OPEN_PREFIXES.sortedByDescending { it.length }) {
        if (cleaned.startsWith("$prefix ")) {
            val name = cleaned.removePrefix("$prefix ").trim()
            if (name.isNotEmpty() && name.split(" ").size <= 4) return name
        }
    }
    return null
}

/** Lowercase, drop spaces/punctuation: "Free Fire!" -> "freefire". */
fun normalizeAppName(name: String): String =
    name.lowercase().replace(Regex("""[\s\-_.,'’]+"""), "")

/**
 * Best-matching installed app label for a spoken name, or null.
 * Tries the Bangla/Hindi alias map first, then exact / prefix /
 * contains matching on normalized labels.
 */
fun matchAppLabel(spokenName: String, labels: List<String>): String? {
    val query = APP_ALIASES[spokenName.trim().lowercase()] ?: spokenName
    val q = normalizeAppName(query)
    if (q.isEmpty()) return null
    val normalized = labels.map { it to normalizeAppName(it) }
    normalized.firstOrNull { it.second == q }?.let { return it.first }
    // "youtube" should match "YouTube Music" only if no exact "YouTube".
    normalized.filter { it.second.startsWith(q) }
        .minByOrNull { it.second.length }?.let { return it.first }
    normalized.filter { q.startsWith(it.second) && it.second.length >= 3 }
        .maxByOrNull { it.second.length }?.let { return it.first }
    normalized.filter { it.second.contains(q) }
        .minByOrNull { it.second.length }?.let { return it.first }
    return null
}

data class InstalledApp(val label: String, val packageName: String)

/** All launchable apps visible via the manifest <queries> declaration. */
fun listLaunchableApps(context: Context): List<InstalledApp> {
    val pm = context.packageManager
    val intent = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER)
    return pm.queryIntentActivities(intent, 0)
        .map {
            InstalledApp(
                label = it.loadLabel(pm).toString(),
                packageName = it.activityInfo.packageName,
            )
        }
        .distinctBy { it.packageName }
}

/**
 * Launch the app matching [spokenName]. Returns the app label on
 * success, null when no installed app matches / cannot be launched.
 */
fun launchAppByVoice(context: Context, spokenName: String): String? {
    val apps = listLaunchableApps(context)
    val label = matchAppLabel(spokenName, apps.map { it.label }) ?: return null
    val app = apps.first { it.label == label }
    val launch = context.packageManager
        .getLaunchIntentForPackage(app.packageName) ?: return null
    launch.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    return try {
        context.startActivity(launch)
        label
    } catch (_: Exception) {
        null
    }
}
