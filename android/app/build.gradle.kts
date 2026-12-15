plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "id.nekokey"
    compileSdk = 34

    defaultConfig {
        applicationId = "id.nekokey"
        minSdk = 26
        targetSdk = 34
        versionCode = 1
        versionName = "0.2.0"
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions { jvmTarget = "17" }
    // Library Rust (libnekokey_core.so) ditaruh di src/main/jniLibs oleh build-rust.sh
}

dependencies {
    implementation("androidx.core:core-ktx:1.13.1")
}
