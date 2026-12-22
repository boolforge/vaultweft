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

A local Android build requires:

1. Android NDK and the Rust targets `aarch64-linux-android` and
   `x86_64-linux-android`.
2. `cargo-ndk` to package the native libraries under Android's
   `jniLibs/<abi>` layout.
3. `uniffi-bindgen` 0.33.0 to generate Kotlin bindings from the compiled
   `libvaultweft_core.so`.
4. JNA 5.12.0 or newer at runtime, as required by the standard UniFFI Kotlin
   backend.

Example commands (run from the repository root):

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo ndk -t arm64-v8a -t x86_64 --platform 26 \
  -o app/src/main/jniLibs build --release -p vaultweft-core
(
  cd crates/vaultweft-core
  uniffi-bindgen generate \
    --library ../../target/aarch64-linux-android/release/libvaultweft_core.so \
    --language kotlin \
    --out-dir ../../app/build/generated/source/uniffi
)
```

## Explicitly not complete yet

The Android Gradle build does not yet invoke these commands, the generated
Kotlin sources are not yet part of the app source set, the native libraries
are not yet packaged by CI, and the Compose UI does not yet call this API.
Therefore Gate 1 remains **open** until generated bindings compile, both
supported ABIs package correctly, and an Android test opens a real KDBX
fixture through SAF on a device or emulator.
