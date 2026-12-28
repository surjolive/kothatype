package com.kothatype.app

/**
 * Pure setup-status logic for the setup screen green ticks.
 * Kept free of Android APIs so it can be unit-tested on the JVM.
 *
 * Developer: surjolive (https://github.com/surjolive)
 */
data class SetupStatus(
    val micPermissionGranted: Boolean,
    val imeEnabled: Boolean,
    val imeSelected: Boolean,
) {
    val allDone: Boolean get() = micPermissionGranted && imeEnabled && imeSelected
    val doneCount: Int get() =
        listOf(micPermissionGranted, imeEnabled, imeSelected).count { it }

    fun overallLine(): String = when {
        allDone -> "✅ সব সেটআপ হয়ে গেছে! যেকোনো app-এ 🎤 চাপ দিয়ে বলুন"
        doneCount == 0 -> "সেটআপ বাকি: নিচের ৩টা ধাপ শেষ করুন"
        else -> "সেটআপ চলছে: $doneCount/৩ ধাপ হয়ে গেছে"
    }
}

/** True if our IME is in the enabled input methods (package match). */
fun isImeEnabled(enabledPackages: List<String>, ourPackage: String): Boolean =
    enabledPackages.any { it == ourPackage }

/** True if the default IME setting points at our package. */
fun isImeSelected(defaultInputMethod: String?, ourPackage: String): Boolean =
    !defaultInputMethod.isNullOrBlank() &&
        (defaultInputMethod == ourPackage ||
            defaultInputMethod.startsWith("$ourPackage/"))

/**
 * Button label: GREEN TICK ✅ when the step is given/done,
 * RED CROSS ❌ when it is not given/done yet.
 */
fun stepLabel(number: String, label: String, done: Boolean): String =
    if (done) "✅ $number. $label — হয়ে গেছে"
    else "❌ $number. $label — বাকি আছে"
