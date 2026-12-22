# Dependency evaluation: KDBX, UniFFI and YubiKey

**Status:** research snapshot; no runtime dependency selected yet  
**Date:** 2026-12-22  
**Scope:** Android-first Vaultweft; Rust core with a deliberately thin Kotlin platform layer

This document records what the upstream documentation currently demonstrates. It is not a security audit, interoperability certification, or proof that any candidate works on Vaultweft's target Android devices.

## Executive decision

1. **Keep the Rust core independent of Android transport APIs.** Do not add a YubiKey Rust transport crate until an Android-compatible transport path is demonstrated on-device.
2. **Prototype YubiKey Android transport through Yubico's official YubiKit Android SDK.** Its documentation explicitly describes USB and NFC support on Android, with modules for YubiOTP challenge-response, OATH, PIV, OpenPGP and FIDO2. This is a more directly evidenced Android path than the Rust `yubikit` crate's documented PC/SC and HID platform layer.
3. **Evaluate UniFFI for the Rust/Kotlin boundary**, but treat binding generation and native-library packaging as separate concerns. UniFFI generates bindings; it does not ship the Rust library into Android.
4. **Evaluate upstream `keepass` as a KDBX parser candidate, not as a complete Vaultweft storage engine.** Its published docs claim KDB/KDBX3/KDBX4 parsing and experimental KDBX4.1 writing. That does not establish all write, merge, repair, KDF, cipher, compatibility, or Android requirements.
5. **Do not add dependencies to the workspace yet.** First build reproducible spikes and test against independent fixtures and target hardware.

## Evidence matrix

| Candidate | What upstream documentation says | Important gap / risk | Current decision |
|---|---|---|---|
| UniFFI | Generates foreign-language bindings for Rust; Kotlin is a fully supported target. | It does not build/package the native library for Android. Gradle integration, ABI packaging, JNI loading, and error/lifetime behavior still need an end-to-end spike. | Prototype boundary only; no version pinned. |
| `keepass` (keepass-rs) | Docs.rs 0.18.9 describes KDB, KDBX3 and KDBX4 parsing; KDBX4.1 writing is explicitly experimental; MIT license. | Parser support is not proof of complete write/edit/merge support or KeePassDX/KeePassXC interoperability. The documentation's wildcard dependency example is not suitable for a reproducible build. | Leading Rust candidate for a test spike; do not yet adopt as the persistence authority. |
| Rust `yubikit` | Docs.rs currently exposes 1.0.0-beta.1 and documents USB CCID/SmartCard, FIDO HID, OTP HID, NFC, OATH, PIV, OpenPGP, CTAP2 and YubiOTP. | Its platform module describes PC/SC and HID implementations. The reviewed documentation does not establish a supported Android transport backend or production security audit. Beta status adds API and maturity risk. | Do not use as Android transport without a target-device proof. Reassess for portable protocol logic only if useful. |
| Yubico YubiKit Android SDK | Official Android SDK docs describe USB and NFC; API 21+ for modules generally. Modules include YubiOTP challenge-response, OATH, PIV, OpenPGP, and FIDO2. Published modules declare Apache-2.0. | Java/Kotlin platform SDK, so it increases the thin Kotlin/platform portion. Version evidence is inconsistent across upstream indexes: release notes list 3.4.0 (2026-12-09), while the JavaDoc index and Maven metadata surfaced during review list older/different module versions. All required modules must be confirmed at one identical published version before pinning. FIDO Android UI is marked experimental. | Preferred Android transport/application integration spike; version pin blocked pending artifact alignment. Keep secrets and vault policy in Rust where feasible. |
| `kdbx4` | Rust crate describes a KDBX4 reader. | Docs.rs shows an old release (0.5.1, 2021); reader-focused scope and age make it a weaker first candidate than current keepass-rs docs. | Do not select. |

## Architecture implications

### Rust owns

- Vault state machine and authorization policy.
- KDBX parsing/serialization decisions and validation.
- Key derivation and cryptographic composition, using established audited primitives where possible.
- Secret lifetime management and zeroization policy.
- Conflict detection and deterministic merge policy, once the format and semantics are specified.
- Stable, narrow UniFFI-facing API. Do not expose internal Rust structures or raw cryptographic implementation details across FFI.

### Android/Kotlin owns

- Android lifecycle and UI.
- Storage Access Framework and document-provider integration.
- USB host and NFC discovery/permission/lifecycle through the official Android SDK where that is the supported path.
- Credential Manager and Android Autofill integration.
- Passing opaque challenge-response results or hardware-operation outcomes into the Rust policy layer; Kotlin must not independently decide that a vault is authenticated.

This division is a pragmatic platform boundary, not a measured 95/5 code ratio. The ratio should not become a target until source/build metrics exist.

## Critical interoperability finding: challenge-response is not one universal KDBX scheme

The phrase "YubiKey HMAC-SHA1 challenge-response" identifies the hardware operation, not the complete KDBX key-composition protocol. Vaultweft must not conflate these designs:

- **KeePassXC-compatible design:** KeePassXC uses the database's master seed as the HMAC-SHA1 challenge and uses the YubiKey response to transform the database encryption key. The challenge changes when the database is saved, so a save requires a new response. KeePassXC does not need the YubiKey's HMAC secret in the application or a sidecar file.
- **KeeChallenge / KeePass 2 plugin design:** KeeChallenge uses the HMAC secret directly in its key-provider flow and stores an additional sidecar file encrypted using a previously calculated challenge-response pair. KeePassXC explicitly documents that this approach is incompatible with its own implementation.
- **KeePassDX direction:** The KeePassDX Hardware Key wiki describes HMAC-SHA1 challenge-response as using the same protocol as KeePassXC and states that KeePassXC-created databases should open with KeePassDX. It separately describes USB OTG and NFC connection paths. This is useful upstream compatibility evidence, but Vaultweft still needs fixtures created by both applications and verified round trips.

Therefore, the initial interoperability target should be **KeePassXC-compatible HMAC-SHA1 key transformation**, with KeePassDX as a required Android interoperability peer. Do not implement KeeChallenge sidecar semantics unless a separately requested compatibility mode is specified and tested.

### Hardware operation facts that constrain the adapter

- Yubico documents HMAC-SHA1 as a 20-byte response to an application-supplied challenge of up to 64 bytes; short/long slot selection is part of the OTP application protocol.
- YubiKit Android's YubiOTP module documents YubiOtpSession, Slot 2 configuration, and calculateHmacSha1. It documents USB via OtpConnection and NFC via SmartCardConnection.
- A slot may be configured to require a physical touch. The application must represent that wait/cancel state in the UI and must not treat a timeout or missing touch as a successful response.
- YubiKit 3.4.0 release notes say calculateHmacSha1 accepts an empty challenge and truncates inputs longer than 64 bytes. Vaultweft must validate the exact challenge length required by the selected KDBX scheme before calling the SDK; never rely on the SDK to reject oversized input. The same release notes state that session/protocol classes are not thread-safe, so serialize access to each session and do not share it across concurrent calls.
- Do not silently configure, overwrite, or delete a YubiKey slot as part of ordinary vault creation. Slot programming is a destructive hardware operation and needs a separate explicit flow, recovery-key handling, and test-device safeguards.

## Required proof before dependency adoption

### UniFFI spike

- Build the Rust library for the Android ABIs we actually intend to ship.
- Generate Kotlin bindings from the same pinned UniFFI version used by the Rust dependency.
- Load the native library in a minimal Android app and call one deterministic function.
- Test errors, byte buffers, object lifetime, thread behavior, cancellation, and repeated calls.
- Verify reproducible Gradle/Cargo builds and record JDK, Gradle, Android Gradle Plugin, NDK, Rust target, and ABI versions.

### YubiKey spike

- Test NFC and USB-C independently on real Android hardware.
- Verify Android USB Host support, permissions, reconnection, NFC tag handling, cancellation, and app-background transitions.
- Start with read-only device discovery and a non-secret capability query.
- Add YubiOTP challenge-response only after defining the exact protocol mode, slot configuration, challenge size, response semantics, and failure handling.
- Test OATH, PIV, OpenPGP, and CTAP2 as separate applications; do not infer that support for one transport/application implies support for all combinations.
- Never log APDUs, challenges, responses, PINs, key material, OTPs, or credential contents.

### KDBX spike

- Build a versioned fixture corpus covering KDBX3 and KDBX4 variants required by the product.
- Include password-only, keyfile-only, composite credentials, malformed headers, truncated files, unsupported KDF parameters, and wrong credentials.
- Cross-open fixtures with KeePassXC and KeePassDX where applicable.
- Test read, modify, save, reopen, and compare semantic content; test byte-for-byte output only where the format/tooling actually promises determinism.
- Explicitly test KDBX4.1 writing before considering it supported.
- Confirm the exact cryptographic algorithms, KDF parameter handling, authenticated-header behavior, and error paths from implementation source and test vectors—not crate marketing text.

## Stop conditions

Do not merge a dependency or mark a feature implemented if any of these are true:

- Android target support is assumed from desktop Linux/macOS/Windows support.
- A parser is described as a complete read/write vault engine.
- A protocol feature is inferred from a similarly named module without a passing fixture/device test.
- A crypto primitive or composition lacks authoritative specification coverage and independent test vectors.
- A dependency's license, maintenance state, transitive dependencies, or MSRV has not been checked.
- The build cannot be reproduced from the committed lockfiles and pinned toolchain.

## Sources

- UniFFI user guide: https://mozilla.github.io/uniffi-rs/next/
- UniFFI Kotlin integration documentation: https://mozilla.github.io/uniffi-rs/next/kotlin/gradle.html
- keepass-rs crate documentation (0.18.9): https://docs.rs/keepass/0.18.9/keepass/
- keepass-rs source repository: https://github.com/sseemayer/keepass-rs
- Rust yubikit crate documentation (1.0.0-beta.1): https://docs.rs/yubikit/1.0.0-beta.1/yubikit/
- Yubico YubiKit Android SDK documentation: https://developers.yubico.com/yubikit-android/
- YubiKit Android release notes: https://developers.yubico.com/yubikit-android/Release_Notes.html
- YubiKit Android Maven coordinates (Android module): https://central.sonatype.com/artifact/com.yubico.yubikit/android
- YubiKit Android Maven coordinates (YubiOTP module): https://central.sonatype.com/artifact/com.yubico.yubikit/yubiotp
- KeePassXC YubiKey challenge-response FAQ: https://keepassxc.org/docs/#faq-yubikey-no-extra-file
- KeePassDX Hardware Key documentation: https://github.com/Kunzisoft/KeePassDX/wiki/Hardware-Key
- YubiKit Android YubiOTP module: https://developers.yubico.com/yubikit-android/yubiotp/
- Yubico YubiKey technical manual (CCID interfaces): https://docs.yubico.com/hardware/yubikey/yk-tech-manual/yk5-physical-attributes.html
- Yubico OATH application documentation: https://docs.yubico.com/hardware/yubikey/yk-tech-manual/yk5-apps-oath.html

**Evidence boundary:** These sources establish documented scope only. They do not establish that Vaultweft has integrated, tested, audited, or shipped any of these capabilities.
