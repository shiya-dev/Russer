plugins { id("com.android.application") }

val signingStoreFile = System.getenv("RUSSER_KEYSTORE_PATH")
val signingConfigured = !signingStoreFile.isNullOrBlank()
val signingStorePassword = System.getenv("RUSSER_KEYSTORE_PASSWORD")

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

    signingConfigs {
        if (signingConfigured) {
            create("release") {
                storeFile = file(signingStoreFile!!)
                storeType = "PKCS12"
                storePassword = signingStorePassword
                // PKCS12 stores use the store password for their private-key entry.
                keyPassword = signingStorePassword
                keyAlias = System.getenv("RUSSER_KEY_ALIAS")
            }
        }
    }

    buildTypes {
        getByName("release") {
            if (signingConfigured) {
                signingConfig = signingConfigs.getByName("release")
            }
        }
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
