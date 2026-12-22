# Android build and platform policy

## Verified toolchain

| Component | Pinned version |
|---|---:|
| Android Gradle Plugin | 9.4.1 |
| Gradle wrapper | 9.8.1 |
| Kotlin Gradle Plugin | 2.5.0 |
| Compose compiler plugin | 2.5.0 |
| Compose BOM | 2026.06.01 |
| Activity Compose | 1.13.0 |
| JDK | 17 |
| Compile / target SDK | 36 |
| Minimum SDK | 26 |

The wrapper distribution is SHA-256 pinned in gradle/wrapper/gradle-wrapper.properties. GitHub Actions installs the Android 36 platform and Build Tools 36.0.0, runs unit tests and assembles a debug APK.

AGP 9.4's new DSL is temporarily disabled with android.newDsl=false because Kotlin Gradle Plugin 2.5.0 still uses the legacy Android extension. AGP built-in Kotlin is disabled so the explicitly pinned Kotlin and Compose compiler plugins own the Kotlin toolchain. Remove these compatibility flags only after the Kotlin plugin supports the new AGP DSL.

Compose 1.12 requires Android API 37. The app deliberately uses the stable Compose 1.11 line through BOM 2026.06.01 and stable SDK 36 rather than requiring an Android preview SDK.

## Security boundary

- The manifest contains no INTERNET, ACCESS_NETWORK_STATE, or broad storage permission.
- Documents are selected through ActivityResultContracts.OpenDocument (SAF).
- The current shell queries only display name and size. It does not read file bytes, derive keys, decrypt, or save a database.
- No persistable URI grant is retained until a durable, revocable URI-storage design exists.
- The Rust KDBX engine is not yet loaded by the Android app; UniFFI and ABI packaging remain Gate 1 work.
