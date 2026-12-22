plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.android)
    alias(libs.plugins.kotlin.compose)
}

android {
    namespace = "org.boolforge.vaultweft"
    compileSdk = 36

    defaultConfig {
        applicationId = "org.boolforge.vaultweft"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    sourceSets.getByName("main") {
        java.srcDir(file("$buildDir/generated/source/uniffi"))
        jniLibs.srcDir(file("$buildDir/generated/jniLibs"))
    }

    buildFeatures {
        compose = true
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17)
    }
}

val prepareVaultweftNative by tasks.registering(Exec::class) {
    group = "build"
    description = "Builds Rust Android libraries and generates UniFFI Kotlin bindings."
    workingDir = rootProject.projectDir
    commandLine("bash", rootProject.file("scripts/build-android-native.sh").absolutePath)
    inputs.files(
        rootProject.fileTree("crates"),
        rootProject.fileTree("vendor/keepass/src"),
        rootProject.file("Cargo.toml"),
        rootProject.file("Cargo.lock"),
        rootProject.file("rust-toolchain.toml"),
        rootProject.file("vendor/keepass/Cargo.toml"),
        rootProject.file("scripts/build-android-native.sh"),
        rootProject.file("crates/vaultweft-core/uniffi.toml"),
    )
    outputs.dir(layout.buildDirectory.dir("generated/source/uniffi"))
    outputs.dir(layout.buildDirectory.dir("generated/jniLibs"))
}

tasks.named("preBuild").configure {
    dependsOn(prepareVaultweftNative)
}

dependencies {
    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.tooling.preview)
    implementation(libs.androidx.compose.material3)
    implementation("net.java.dev.jna:jna:5.19.1@aar")

    debugImplementation(libs.androidx.compose.ui.tooling)
    testImplementation(libs.junit)
    androidTestImplementation("androidx.test:runner:1.7.0")
    androidTestImplementation("androidx.test.ext:junit:1.3.0")
}
