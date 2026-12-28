package com.kothatype.app

import android.content.Context
import android.content.Intent
import androidx.core.content.FileProvider
import java.io.File
import java.net.HttpURLConnection
import java.net.URL

/**
 * Auto-update via GitHub Releases (free, no API key):
 * checks the latest release of surjolive/kothatype, and if its tag is
 * newer than the installed version, downloads KothaType.apk and opens
 * the system installer. Android always requires the user to tap
 * "Install" once -- that is an OS security rule, no app can skip it.
 *
 * Developer: surjolive (https://github.com/surjolive)
 */
const val UPDATE_API_URL =
    "https://api.github.com/repos/surjolive/kothatype/releases/latest"

/** Compare dotted versions ("v1.3.0" vs "1.2.1"). >0 if a is newer. */
fun compareVersions(a: String, b: String): Int {
    fun parts(v: String) = v.trim().removePrefix("v").removePrefix("V")
        .split(".").map { it.takeWhile { c -> c.isDigit() }.toIntOrNull() ?: 0 }
    val pa = parts(a); val pb = parts(b)
    for (i in 0 until maxOf(pa.size, pb.size)) {
        val d = (pa.getOrElse(i) { 0 }) - (pb.getOrElse(i) { 0 })
        if (d != 0) return d
    }
    return 0
}

fun isNewerVersion(latestTag: String, currentVersion: String): Boolean =
    compareVersions(latestTag, currentVersion) > 0

data class UpdateInfo(val tag: String, val apkUrl: String)

/**
 * Parse a GitHub "latest release" JSON body; null if no .apk asset.
 * Regex-based so it unit-tests on the JVM without org.json.
 */
fun parseLatestRelease(json: String): UpdateInfo? {
    val tag = Regex("\"tag_name\"\\s*:\\s*\"([^\"]+)\"")
        .find(json)?.groupValues?.get(1)?.ifBlank { null } ?: return null
    val assetPattern = Regex(
        "\"name\"\\s*:\\s*\"([^\"]+)\"[\\s\\S]*?" +
            "\"browser_download_url\"\\s*:\\s*\"([^\"]+)\"")
    for (match in assetPattern.findAll(json)) {
        val (name, url) = match.destructured
        if (name.endsWith(".apk", ignoreCase = true) && url.isNotBlank()) {
            return UpdateInfo(tag, url)
        }
    }
    return null
}

object UpdateChecker {

    sealed interface Result {
        data class UpToDate(val current: String) : Result
        data class Available(val info: UpdateInfo) : Result
        data class Failed(val message: String) : Result
    }

    /** Network call -- run off the UI thread. Never throws. */
    fun check(currentVersion: String): Result {
        return try {
            val conn = URL(UPDATE_API_URL).openConnection() as HttpURLConnection
            conn.setRequestProperty("Accept", "application/vnd.github+json")
            conn.setRequestProperty("User-Agent", "KothaType-Android")
            conn.connectTimeout = 10_000
            conn.readTimeout = 10_000
            when (conn.responseCode) {
                200 -> {
                    val body = conn.inputStream.bufferedReader().readText()
                    val info = parseLatestRelease(body)
                        ?: return Result.Failed(
                            "Update পাওয়া যায়নি (release-এ APK নেই)")
                    if (isNewerVersion(info.tag, currentVersion)) {
                        Result.Available(info)
                    } else {
                        Result.UpToDate(currentVersion)
                    }
                }
                404 -> Result.Failed("এখনো কোনো update release হয়নি")
                else -> Result.Failed("Update check হয়নি (HTTP ${conn.responseCode})")
            }
        } catch (e: Exception) {
            Result.Failed("Internet সমস্যা — update check হয়নি (${e.message})")
        }
    }

    /**
     * Download the APK to cache and launch the system installer.
     * onStatus gets Bangla progress text. Runs its own thread; callbacks
     * may arrive off the UI thread -- caller must post to UI.
     */
    fun downloadAndInstall(
        context: Context,
        info: UpdateInfo,
        onStatus: (String) -> Unit,
    ) {
        Thread {
            try {
                onStatus("⬇ Update ${info.tag} download হচ্ছে…")
                val dir = File(context.cacheDir, "updates").apply { mkdirs() }
                val apk = File(dir, "KothaType.apk")
                val conn = URL(info.apkUrl).openConnection() as HttpURLConnection
                conn.instanceFollowRedirects = true
                conn.setRequestProperty("User-Agent", "KothaType-Android")
                conn.connectTimeout = 15_000
                conn.readTimeout = 60_000
                val total = conn.contentLengthLong
                conn.inputStream.use { input ->
                    apk.outputStream().use { output ->
                        val buffer = ByteArray(64 * 1024)
                        var done = 0L
                        while (true) {
                            val read = input.read(buffer)
                            if (read <= 0) break
                            output.write(buffer, 0, read)
                            done += read
                            if (total > 0) {
                                onStatus("⬇ Download হচ্ছে… ${done * 100 / total}%")
                            }
                        }
                    }
                }
                onStatus("✅ Download শেষ — Install চাপ দিন")
                val uri = FileProvider.getUriForFile(
                    context, "${context.packageName}.fileprovider", apk)
                val intent = Intent(Intent.ACTION_VIEW).apply {
                    setDataAndType(uri, "application/vnd.android.package-archive")
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                    addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                }
                context.startActivity(intent)
            } catch (e: Exception) {
                onStatus("❌ Update download হয়নি (${e.message}) — আবার চেষ্টা করুন")
            }
        }.start()
    }
}
