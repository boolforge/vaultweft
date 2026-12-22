# Implementation status

This file is the source of truth for what exists. A roadmap item is not a supported feature.

## Current baseline

- [x] Public GitHub repository created.
- [x] Minimal Cargo workspace and platform-independent core crate.
- [x] Rust formatting, tests, and Clippy CI workflow.
- [x] Native Android Gradle project, checksum-pinned wrapper, Compose shell and reproducible debug build.
- [x] Android SAF database and optional key-file selection, bounded streaming reads, and credential entry.
- [ ] UniFFI Android runtime integration. Compose now calls the generated API for password/key-file opening, entry listing, explicit password reveal and lock. Gradle generates bindings and packages arm64-v8a/x86_64 with JNA. Android instrumentation now exercises KDBX 3/4.1 fixtures and wrong-password rejection through UniFFI; emulator CI for the current UI revision must pass. Provider-backed SAF end-to-end tests, inactivity timeout handling and real-device verification remain open. The app now locks its Rust session and clears visible secrets when the Activity leaves the foreground; a slow unlock completing after backgrounding is closed rather than installed.
- [ ] NFC IsoDep and USB Host transport prototypes.
- [x] Pinned, vendored keepass-rs 0.18.9 parser integration for KDB/KDBX3/KDBX4.
- [x] Narrow UniFFI Rust API delegates password/keyfile opening and entry metadata to the upstream parser; explicit password retrieval uses a Rust-owned SecretBytes object with scalar byte access to avoid an unzeroized temporary Rust Vec; its internal buffer is zeroized on drop and Kotlin must wipe its assembled ByteArray. The vendored upstream Value<T> also zeroizes unprotected entry-field and attachment values on drop; the workspace has a regression test for this behavior. No second KDBX data model or cryptography implementation.
- [x] KDBX 4.1 parser fixture from KeePassXC, upstream 4.1 semantic-feature suite and experimental writer round-trip tests (writer feature enabled only for test builds).
- [x] KDBX 4.1 independent KeePassXC CLI reader test and Android ARM64 core compilation.
- [x] KDBX 4.1 compatibility/preservation gate documented in docs/research/kdbx41-validation.md.
- [x] Preflight KDBX 3/4 KDF resource caps before upstream key derivation; bound total input, header and KDF dictionary sizes; provide a size-bounded reader API; cap GZip output and authenticated HMAC block-stream aggregation. Regression tests cover KDF budget rejection, malformed/truncated headers, decompression bombs, multi-block aggregate limits and truncated block headers. Issue #15 remains open for its full adversarial/compatibility acceptance matrix and independent review.
- [ ] Production KDBX writer approval: full compatibility matrix, unknown-field preservation, independent KeePass/KeePassXC validation, fuzzing and atomic storage.
- [ ] YubiKey OTP challenge-response interoperability tests.
- [ ] Secret-lifetime and zeroization review.
- [ ] OATH, FIDO2/CTAP2, PIV, and OpenPGP integrations.
- [ ] Autofill and Credential Manager integration.
- [ ] SAF concurrency and provider-specific write-safety tests.
- [ ] F-Droid metadata and reproducible release verification.

## Phase gates

### Gate 0 — repository foundation
Pass when formatting, workspace tests, and Clippy pass in GitHub Actions.

### Gate 1 — Android/Rust boundary
Pass only when generated UniFFI bindings load the Rust library in the Android app, supported ABI packaging is verified, and lifecycle/error behavior is tested. The Compose/SAF shell alone does not pass this gate.

### Gate 2 — KDBX compatibility
The read-only parser, KDBX 3/4 fixtures, KDBX 4.1 semantic regression tests and an independent KeePassXC CLI reader test exist. Production writing remains blocked on bounded decompression, HMAC block-stream limits, unknown-field preservation, broader KDF/cipher matrices, fuzzing and atomic storage. Include password-only, keyfile, and KeePassXC-compatible HMAC-SHA1 challenge-response cases; explicitly reject unverified KeeChallenge sidecar compatibility claims.

### Gate 3 — YubiKey transport and challenge-response
Prototype NFC and USB transports separately using documented Android SDK paths. Validate HMAC-SHA1 challenge-response semantics, APDU framing, Slot 2 behavior, touch/cancel handling, and cross-app database compatibility against official documentation, real hardware, and fixtures. Never write a slot or change a PIN in automated tests without explicit test-device safeguards.

### Gate 4 — additional applets and Android services
Add OATH, FIDO2, PIV, OpenPGP, Autofill, and Credential Manager as separately tested capabilities.

### Gate 5 — release security
Run dependency/license audits, threat-model review, Android permission review, reproducibility checks, and independent security testing.

## Rules for status updates

A feature moves to implemented only when code exists, relevant tests pass, and its supported scope is documented. CI green is necessary but does not establish cryptographic correctness or hardware interoperability.
