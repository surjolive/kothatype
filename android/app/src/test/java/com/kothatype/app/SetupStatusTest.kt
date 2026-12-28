package com.kothatype.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SetupStatusTest {

    @Test fun allDoneOnlyWhenEveryStepDone() {
        assertTrue(SetupStatus(true, true, true).allDone)
        assertFalse(SetupStatus(false, true, true).allDone)
        assertFalse(SetupStatus(true, false, true).allDone)
        assertFalse(SetupStatus(true, true, false).allDone)
        assertEquals(2, SetupStatus(true, false, true).doneCount)
    }

    @Test fun greenTickWhenDoneRedCrossWhenNot() {
        assertTrue(stepLabel("১", "Microphone permission দিন", true)
            .startsWith("✅"))
        assertTrue(stepLabel("১", "Microphone permission দিন", false)
            .startsWith("❌"))
    }

    @Test fun imeEnabledMatchesOurPackage() {
        assertTrue(isImeEnabled(
            listOf("com.google.android.inputmethod.latin", "com.kothatype.app"),
            "com.kothatype.app"))
        assertFalse(isImeEnabled(
            listOf("com.google.android.inputmethod.latin"), "com.kothatype.app"))
        assertFalse(isImeEnabled(emptyList(), "com.kothatype.app"))
    }

    @Test fun imeSelectedMatchesDefaultSetting() {
        assertTrue(isImeSelected(
            "com.kothatype.app/.KothaTypeImeService", "com.kothatype.app"))
        assertTrue(isImeSelected("com.kothatype.app", "com.kothatype.app"))
        assertFalse(isImeSelected(
            "com.google.android.inputmethod.latin/.LatinIME", "com.kothatype.app"))
        assertFalse(isImeSelected(null, "com.kothatype.app"))
        assertFalse(isImeSelected("", "com.kothatype.app"))
        // A different package that merely starts with ours must not match.
        assertFalse(isImeSelected(
            "com.kothatype.app2/.Ime", "com.kothatype.app"))
    }

    @Test fun overallLineReflectsProgress() {
        assertTrue(SetupStatus(true, true, true).overallLine().startsWith("✅"))
        assertTrue(SetupStatus(true, false, false).overallLine().contains("1/৩"))
    }
}
