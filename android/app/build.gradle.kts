plugins { id("com.android.application") }

android {
    namespace = "dev.russer.browser"
    compileSdk = 35

    defaultConfig {
        applicationId = "dev.russer.browser"
        minSdk = 23
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"
    }

    splits {
        abi {
            isEnable = true
            reset()
            include("arm64-v8a", "armeabi-v7a")
            isUniversalApk = true
        }
    }
}
