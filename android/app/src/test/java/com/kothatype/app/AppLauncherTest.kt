package com.kothatype.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class AppLauncherTest {

    private val installed = listOf(
        "YouTube", "YouTube Music", "WhatsApp", "Facebook", "Messenger",
        "Free Fire", "Camera", "Settings", "Chrome", "TikTok", "Discord",
        "bKash", "KothaType",
    )

    @Test fun parsesBanglaOpenCommand() {
        assertEquals("youtube", parseOpenAppCommand("YouTube খোলো"))
        assertEquals("ইউটিউব", parseOpenAppCommand("ইউটিউব খোলো"))
        assertEquals("ফ্রি ফায়ার", parseOpenAppCommand("ফ্রি ফায়ার খুলো।"))
    }

    @Test fun parsesEnglishAndHindiOpenCommand() {
        assertEquals("whatsapp", parseOpenAppCommand("open WhatsApp"))
        assertEquals("कैमरा", parseOpenAppCommand("कैमरा खोलो"))
        assertEquals("chrome", parseOpenAppCommand("open chrome"))
    }

    @Test fun normalDictationIsNotAnOpenCommand() {
        assertNull(parseOpenAppCommand("আমি YouTube দেখি"))
        assertNull(parseOpenAppCommand("আজকে খেলা খোলো মাঠে যাব সবাই মিলে একসাথে"))
        assertNull(parseOpenAppCommand("আমি ভালো আছি"))
        assertNull(parseOpenAppCommand(""))
    }

    @Test fun matchesTransliteratedNames() {
        assertEquals("YouTube",
            matchAppLabel(parseOpenAppCommand("ইউটিউব খোলো")!!, installed))
        assertEquals("WhatsApp",
            matchAppLabel(parseOpenAppCommand("হোয়াটসঅ্যাপ খোলো")!!, installed))
        assertEquals("Free Fire",
            matchAppLabel(parseOpenAppCommand("ফ্রি ফায়ার খোলো")!!, installed))
        assertEquals("Camera",
            matchAppLabel(parseOpenAppCommand("कैमरा खोलो")!!, installed))
        assertEquals("bKash",
            matchAppLabel(parseOpenAppCommand("বিকাশ খোলো")!!, installed))
    }

    @Test fun exactMatchBeatsPrefixMatch() {
        assertEquals("YouTube", matchAppLabel("youtube", installed))
        assertEquals("YouTube Music", matchAppLabel("youtube music", installed))
    }

    @Test fun unknownAppReturnsNull() {
        assertNull(matchAppLabel("nonexistentapp", installed))
        assertNull(matchAppLabel("", installed))
    }
}
