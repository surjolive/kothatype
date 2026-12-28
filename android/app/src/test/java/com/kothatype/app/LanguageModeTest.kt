package com.kothatype.app

import org.junit.Assert.assertEquals
import org.junit.Test

class LanguageModeTest {
    @Test fun cycle() {
        // বাংলা -> English -> हिन्दी -> Auto -> বাংলা
        assertEquals(LanguageMode.ENGLISH, LanguageMode.BANGLA.next())
        assertEquals(LanguageMode.HINDI, LanguageMode.ENGLISH.next())
        assertEquals(LanguageMode.AUTO, LanguageMode.HINDI.next())
        assertEquals(LanguageMode.BANGLA, LanguageMode.AUTO.next())
    }
    @Test fun locales() {
        assertEquals("bn-BD", LanguageMode.BANGLA.localeTag)
        assertEquals("en-US", LanguageMode.ENGLISH.localeTag)
        assertEquals("hi-IN", LanguageMode.HINDI.localeTag)
    }
}
