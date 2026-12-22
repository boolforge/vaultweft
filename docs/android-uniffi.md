# Android / UniFFI boundary

## Current implementation

The Rust core now exposes a deliberately small UniFFI surface in
`crates/vaultweft-core/src/uniffi_api.rs`:

- `open_vault(data, password_utf8)` opens a database using the upstream
  keepass-rs parser and a master password.
- `open_vault_with_keyfile(data, password_utf8, keyfile)` delegates key-file
  parsing to keepass-rs.
- `VaultSession.list_entries()` returns UUID, group path, title, username and
  URL metadata, never passwords.
- `VaultSession.password_bytes_for_entry(id)` returns a `SecretBytes` object
  only on explicit request. Read `SecretBytes.len()` and then retrieve bytes
  individually with `SecretBytes.byte_at(index)`. This avoids creating a
  temporary Rust `Vec` that UniFFI would serialize without zeroization. The
  Android caller must wipe its assembled `ByteArray` immediately after use;
  the Rust-owned source buffer is zeroized when the handle is dropped.
- `VaultSession.entry_count()` returns the number of entries.

The API does not implement KDBX parsing, KDFs, decryption, XML parsing or
protected-field semantics. Those remain the responsibility of the pinned
upstream engine. The vendored upstream `Value<T>` type is additionally hardened:
its `Unprotected(T)` payload is zeroized on drop, while `Protected(SecretBox<T>)`
continues to use `secrecy`'s zeroizing secret container. Entry fields and
attachment payloads use this type. A workspace regression test verifies the
unprotected-value drop behavior.

## Credential handling contract

Pass the master password as UTF-8 bytes, not a Kotlin `String`. The Rust
boundary consumes and zeroizes its byte buffer, zeroizes the temporary Rust
string, and hands the password to the upstream zeroizing `DatabaseKey`.
The Android caller must also wipe its own mutable `ByteArray` after the call.
Key-file input buffers are likewise zeroized in Rust after the upstream key
object has been constructed; the upstream `DatabaseKey` owns its own
zeroize-on-drop copy for the duration of the open operation.

Do not persist passwords in Compose state, saved state, logs, analytics or
crash reports. Keep a session handle only while the vault is unlocked and
release it on lock / background timeout.

## Native build and binding generation

The core is configured as both `cdylib` and `rlib`. The Kotlin package and
native library name are pinned in `crates/vaultweft-core/uniffi.toml`.

The Android Gradle `preBuild` dependency now invokes
`scripts/build-android-native.sh`. That script installs pinned cargo-ndk 4.1.2
and UniFFI 0.33.0 CLI tools when absent, generates Kotlin from the **host**
`libvaultweft_core.so` (host bindgen cannot load an Android ELF), then builds
and packages `arm64-v8a` and `x86_64` libraries at Android API 26. Generated
Kotlin and JNI libraries are placed under `app/build/generated/`, not tracked
source directories. JNA 5.19.1 is included as an Android AAR.

Run the normal Android build from the repository root:

```sh
./gradlew :app:testDebugUnitTest :app:assembleDebug
```

The task requires JDK 17, Android SDK 36, an installed Android NDK, and Rust
stable with rustup. `ANDROID_NDK_HOME` may select a specific NDK installation.

## Explicitly not complete yet

The Gradle build now invokes the native preparation script and includes the
generated Kotlin and JNI directories. This integration is not yet verified by
a successful Android CI run, and the Compose UI does not yet call the API.
Therefore Gate 1 remains **open** until CI proves binding compilation and both
ABI packages, and an Android test opens a real KDBX fixture through SAF on a
device or emulator.
