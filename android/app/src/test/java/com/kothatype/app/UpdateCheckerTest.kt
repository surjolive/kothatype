package com.kothatype.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class UpdateCheckerTest {

    @Test fun newerTagDetected() {
        assertTrue(isNewerVersion("v1.3.0", "1.2.1"))
        assertTrue(isNewerVersion("v2.0.0", "1.9.9"))
        assertTrue(isNewerVersion("1.3.1", "1.3.0"))
    }

    @Test fun sameOrOlderNotNewer() {
        assertFalse(isNewerVersion("v1.3.0", "1.3.0"))
        assertFalse(isNewerVersion("v1.2.0", "1.3.0"))
        assertFalse(isNewerVersion("v1.3", "1.3.0"))
    }

    @Test fun parseReleaseFindsApkAsset() {
        val json = """
            {"tag_name":"v1.3.0","assets":[
              {"name":"KothaType.exe","browser_download_url":"https://x/KothaType.exe"},
              {"name":"KothaType.apk","browser_download_url":"https://x/KothaType.apk"}
            ]}
        """.trimIndent()
        val info = parseLatestRelease(json)
        assertEquals("v1.3.0", info?.tag)
        assertEquals("https://x/KothaType.apk", info?.apkUrl)
    }

    @Test fun parseReleaseWithoutApkIsNull() {
        assertNull(parseLatestRelease(
            """{"tag_name":"v1.3.0","assets":[]}"""))
        assertNull(parseLatestRelease("""{"assets":[]}"""))
    }

    @Test fun settingsDefaults() {
        val s = Settings()
        assertEquals(LanguageMode.AUTO, s.defaultLanguage)
        assertEquals(TranslateMode.OFF, s.translatorDefault)
        assertTrue(s.autoUpdateCheck)
        assertTrue(s.historyEnabled)
    }

    @Test fun cleanupFlagsRespected() {
        assertEquals("hello, world",
            cleanupText("hello comma world", spokenPunctuation = true,
                autoCapitalize = false))
        assertEquals("Hello comma world",
            cleanupText("hello comma world", spokenPunctuation = false,
                autoCapitalize = true))
    }
}
