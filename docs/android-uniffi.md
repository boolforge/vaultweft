# Android / UniFFI boundary

## Current implementation

The Rust core now exposes a deliberately small UniFFI surface in
`crates/vaultweft-core/src/uniffi_api.rs`:

- `open_vault(data, password_utf8)` opens a database using the upstream
  keepass-rs parser and a master password.
- `open_vault_with_keyfile(data, password_utf8, keyfile)` delegates key-file
  parsing to keepass-rs.
- `VaultSession.list_entries()` returns UUID, group path, title, username, URL
  and a `has_password` flag, never password contents.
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

The FFI accepts the master password as UTF-8 bytes, not a Kotlin `String`. The
Rust boundary consumes and zeroizes its byte buffer, zeroizes the temporary
Rust string, and hands the password to the upstream zeroizing `DatabaseKey`.
The Android caller also wipes its mutable `ByteArray` after the call. Key-file
input buffers are likewise zeroized in Rust after the upstream key object has
been constructed; the upstream `DatabaseKey` owns its own zeroize-on-drop copy
for the duration of the open operation.

Android's text input API currently requires a transient Kotlin `String` in
Compose state. It is not saveable, is cleared as soon as unlock starts, and is
never logged or sent to analytics; its immutable backing memory cannot be
explicitly zeroized. The UTF-8 byte copy is wiped in `finally`. Do not add
saved-state, autofill, analytics or crash-report persistence for this field.
The Rust session is released on explicit lock, Back, or composable disposal.
An inactivity/background lock timeout remains future work.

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

## Android runtime integration status

Compose now uses the generated UniFFI API. SAF opens the database and optional
key file; streams are bounded to 128 MiB and 1 MiB respectively. Password
conversion and KDBX parsing run on `Dispatchers.IO`; temporary input arrays are
zeroized in `finally`. The UI lists non-secret entry metadata, reveals a
password only after an explicit action, wipes the copied bytes, closes the
Rust secret handle, and auto-hides the displayed string after 30 seconds. The
vault can be locked explicitly or with Back, which releases the Rust session.

Android instrumentation tests now exercise the native bridge against real
KDBX 3 and 4.1 fixtures and verify wrong-password rejection. The emulator CI
run for this UI revision is pending. These tests load fixtures from test assets;
a provider-backed end-to-end SAF test, key-file fixture coverage,
inactivity/background locking, and a real-device test remain open. Gate 1
remains **open** until emulator CI and device checks pass. KDBX writing remains
disabled.
