# KothaType release (R8) rules.
# ML Kit Translate and AndroidX ship their own consumer rules; the app
# itself uses no reflection, so no extra keeps are needed. The IME
# service and MainActivity are referenced from the manifest and kept
# automatically.
