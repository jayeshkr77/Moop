plugins { id("com.android.application") }

android {
    namespace = "moop.phone"
    compileSdk = 35

    defaultConfig {
        // Must stay exactly 10 characters: Termux packages embed /data/data/com.termux
        // and are patched in place to this path.
        applicationId = "moop.phone"
        minSdk = 29
        // 28 is the last target allowed to execute files the app downloaded.
        targetSdk = 28
        versionCode = 1
        versionName = "0.1.0"
        ndk { abiFilters += "arm64-v8a" }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    packaging {
        jniLibs {
            useLegacyPackaging = true
            // A zip file, not a library, so there are no symbols to strip.
            keepDebugSymbols += "**/libbootstrap.so"
        }
    }
    lint { disable += "ExpiredTargetSdkVersion" }
}
