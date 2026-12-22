# Android native bridge build

The Android Gradle build owns the native preparation step. Before preBuild, it
runs scripts/build-android-native.sh, which:

1. Builds the host vaultweft_core cdylib and generates Kotlin bindings with the
   pinned UniFFI 0.33.0 CLI. Binding generation uses the host library; an
   Android ELF cannot be loaded by the host-side bindgen process.
2. Builds arm64-v8a and x86_64 shared libraries with cargo-ndk 4.1.2
   and Android API 26 as the minimum.
3. Places generated Kotlin and native libraries under Gradle's build directory.
   They are not checked into source control.

Gradle compiles generated bindings and packages the two ABIs. JNA 5.19.1 is
included as an Android AAR, as required by UniFFI's Kotlin runtime.

## Local prerequisites

- JDK 17
- Android SDK platform 36 and Android NDK 27.2.12479018 (or another installed
  NDK selected through ANDROID_NDK_HOME)
- Rust stable with rustup
- Network access on the first build so the pinned cargo tools and dependencies
  can be installed/downloaded

Run:

    ./gradlew :app:testDebugUnitTest :app:assembleDebug

The Gradle task installs the pinned cargo tools if missing. It never writes
generated bindings or native binaries into tracked source directories.

## Runtime boundary

This build step only makes the Rust bridge available to the app. It does not
claim that the Compose UI opens or decrypts a vault. SAF loading, bounded file
reads, credential entry, lifecycle handling, and real-device KDBX verification
remain separate integration work.
