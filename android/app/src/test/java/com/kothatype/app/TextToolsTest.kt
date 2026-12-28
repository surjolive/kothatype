package com.kothatype.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class TextToolsTest {

    @Test fun translatorOffByDefaultMeansNoTranslation() {
        assertNull(resolveDirection(TranslateMode.OFF, "আমি ভালো আছি"))
        assertNull(resolveDirection(TranslateMode.OFF, "I am fine"))
    }

    @Test fun explicitDirections() {
        assertEquals(TranslateDirection("bn", "en"),
            resolveDirection(TranslateMode.BN_TO_EN, "যেকোনো"))
        assertEquals(TranslateDirection("en", "bn"),
            resolveDirection(TranslateMode.EN_TO_BN, "anything"))
    }

    @Test fun autoDetectsScript() {
        assertEquals(TranslateDirection("bn", "en"),
            resolveDirection(TranslateMode.AUTO, "আমি ভালো আছি"))
        assertEquals(TranslateDirection("en", "bn"),
            resolveDirection(TranslateMode.AUTO, "I am fine"))
        assertNull(resolveDirection(TranslateMode.AUTO, "123"))
    }

    @Test fun hindiDirections() {
        assertEquals(TranslateDirection("bn", "hi"),
            resolveDirection(TranslateMode.BN_TO_HI, "যেকোনো"))
        assertEquals(TranslateDirection("hi", "bn"),
            resolveDirection(TranslateMode.HI_TO_BN, "कुछ भी"))
        assertEquals("hi", detectScript("मैं ठीक हूँ"))
        assertEquals(TranslateDirection("hi", "bn"),
            resolveDirection(TranslateMode.AUTO, "मैं ठीक हूँ"))
    }

    @Test fun translateModeCycleReturnsToOff() {
        var mode = TranslateMode.OFF
        repeat(6) { mode = mode.next() }
        assertEquals(TranslateMode.OFF, mode)
    }

    @Test fun hindiVoiceCommandsAndPunctuation() {
        assertEquals(VoiceCommand.DELETE_LAST, parseVoiceCommand("मिटा दो"))
        assertEquals(VoiceCommand.COPY_LAST, parseVoiceCommand("कॉपी करो"))
        assertEquals(VoiceCommand.NEW_LINE, parseVoiceCommand("नई लाइन"))
        assertEquals(VoiceCommand.TRANSLATE_ON, parseVoiceCommand("अनुवाद चालू करो"))
        assertEquals(VoiceCommand.TRANSLATE_OFF, parseVoiceCommand("अनुवाद बंद करो"))
        assertEquals("मैं ठीक हूँ।", cleanupText("मैं ठीक हूँ पूर्ण विराम"))
    }

    @Test fun spokenPunctuation() {
        assertEquals("Hello, world.", cleanupText("hello comma world full stop"))
        assertEquals("আমি ভালো আছি।", cleanupText("আমি ভালো আছি দাঁড়ি"))
    }

    @Test fun autoCapitalization() {
        assertEquals("Hello world. I am fine",
            cleanupText("hello world. i am fine"))
    }

    @Test fun voiceCommands() {
        assertEquals(VoiceCommand.DELETE_LAST, parseVoiceCommand("delete last"))
        assertEquals(VoiceCommand.DELETE_LAST, parseVoiceCommand("মুছে ফেলো"))
        assertEquals(VoiceCommand.COPY_LAST, parseVoiceCommand("Copy last."))
        assertEquals(VoiceCommand.COPY_LAST, parseVoiceCommand("কপি করো"))
        assertEquals(VoiceCommand.NEW_LINE, parseVoiceCommand("নতুন লাইন"))
        assertEquals(VoiceCommand.TRANSLATE_ON, parseVoiceCommand("অনুবাদ চালু করো"))
        assertEquals(VoiceCommand.TRANSLATE_OFF, parseVoiceCommand("translator off"))
    }

    @Test fun capitalizeAfterEverySentenceEnd() {
        assertEquals("Hello. How are you? I am fine! Great",
            cleanupText("hello. how are you? i am fine! great"))
        // No space after the stop in the raw dictation still splits.
        assertEquals("Hello. World", cleanupText("hello.world"))
        assertEquals("Wow! Nice? Yes", cleanupText("wow!nice?yes"))
        // Bangla danda: spacing fixed, next English word capitalized.
        assertEquals("আমি ভালো আছি। You?", cleanupText("আমি ভালো আছি ।you ?"))
    }

    @Test fun noSpaceBeforePunctuationAndSingleSpaces() {
        assertEquals("Hello, world; yes: ok (really) 50%!",
            cleanupText("hello ,  world ;   yes : ok ( really ) 50 % !"))
        assertEquals("One two three", cleanupText("one \t  two   three"))
        assertEquals("Hello, world", cleanupText("hello,world"))
    }

    @Test fun numbersAndEllipsisUntouched() {
        assertEquals("Price is 3.14 taka, total 1,000",
            cleanupText("price is 3.14 taka, total 1,000"))
        assertEquals("Wait... Then go", cleanupText("wait... then go"))
        assertEquals("Hello. World", cleanupText("hello.. world"))
    }

    @Test fun lineBreaksTidiedAndCapitalized() {
        assertEquals("First line\nSecond line",
            cleanupText("first line \n  second line"))
        assertEquals("One\n\nTwo", cleanupText("one\n\n\n\ntwo"))
    }

    @Test fun cleanupSwitchesRespected() {
        assertEquals("hello. world",
            cleanupText("hello. world", autoCapitalize = false))
        assertEquals("Hello comma world",
            cleanupText("hello comma world", spokenPunctuation = false))
    }

    @Test fun historySearchFilters() {
        val items = listOf("আমি ভালো আছি", "Hello World", "hello again", "ধন্যবাদ")
        assertEquals(items, filterHistory(items, ""))
        assertEquals(items, filterHistory(items, "   "))
        assertEquals(listOf("Hello World", "hello again"),
            filterHistory(items, "HELLO"))
        assertEquals(listOf("আমি ভালো আছি"), filterHistory(items, "ভালো"))
        assertEquals(emptyList<String>(), filterHistory(items, "xyz"))
    }

    @Test fun sentencesAreNotCommands() {
        assertNull(parseVoiceCommand("delete last week's file"))
        assertNull(parseVoiceCommand("আমি ভালো আছি"))
    }
}
