package com.kothatype.app

import org.junit.Assert.assertEquals
import org.junit.Test

class LanguageModeTest {
    @Test fun cycle() {
        assertEquals(LanguageMode.ENGLISH, LanguageMode.BANGLA.next())
        assertEquals(LanguageMode.BANGLA, LanguageMode.AUTO.next())
    }
    @Test fun locales() {
        assertEquals("bn-BD", LanguageMode.BANGLA.localeTag)
        assertEquals("en-US", LanguageMode.ENGLISH.localeTag)
    }
}
