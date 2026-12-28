import java.util.Properties
import java.io.FileInputStream

plugins { id("com.android.application"); id("org.jetbrains.kotlin.android") }
android {
    namespace = "com.kothatype.app"
    compileSdk = 34
    defaultConfig {
        applicationId = "com.kothatype.app"
        minSdk = 26          // Android 8.0+
        targetSdk = 34
        versionCode = 10
        versionName = "1.5.3"
    }
    // Play Store release: signed AAB via `bundleRelease`. Signing is
    // applied only when android/keystore.properties exists (never
    // committed; see PLAY_STORE.md). Without it the release build is
    // unsigned and still compiles for verification.
    val keystorePropsFile = rootProject.file("keystore.properties")
    signingConfigs {
        if (keystorePropsFile.exists()) {
            create("release") {
                val props = Properties()
                FileInputStream(keystorePropsFile).use { props.load(it) }
                storeFile = file(props.getProperty("storeFile"))
                storePassword = props.getProperty("storePassword")
                keyAlias = props.getProperty("keyAlias")
                keyPassword = props.getProperty("keyPassword")
            }
        }
    }
    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
            signingConfigs.findByName("release")?.let { signingConfig = it }
        }
    }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17
                     targetCompatibility = JavaVersion.VERSION_17 }
    kotlinOptions { jvmTarget = "17" }
}
dependencies {
    implementation("androidx.core:core-ktx:1.13.1")
    implementation("androidx.appcompat:appcompat:1.7.0")
    // On-device Bangla <-> English translation (free, no API key).
    implementation("com.google.mlkit:translate:17.0.3")
    testImplementation("junit:junit:4.13.2")
}
