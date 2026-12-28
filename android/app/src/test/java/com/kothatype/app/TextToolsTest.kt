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

    @Test fun sentencesAreNotCommands() {
        assertNull(parseVoiceCommand("delete last week's file"))
        assertNull(parseVoiceCommand("আমি ভালো আছি"))
    }
}
