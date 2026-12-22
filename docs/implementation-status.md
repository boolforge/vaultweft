# Implementation status

This file is the source of truth for what exists. A roadmap item is not a supported feature.

## Current baseline

- [x] Public GitHub repository created.
- [x] Minimal Cargo workspace and platform-independent core crate.
- [x] Rust formatting, tests, and Clippy CI workflow.
- [ ] Android Gradle project and reproducible Android build.
- [ ] UniFFI Android proof-of-concept.
- [ ] NFC IsoDep and USB Host transport prototypes.
- [x] Pinned `keepass` 0.18.9 parser integration for KDB/KDBX3/KDBX4.
- [x] KDBX 4.1 parser fixture from KeePassXC, upstream 4.1 semantic-feature suite and experimental writer round-trip tests (writer feature enabled only for test builds).
- [x] KDBX 4.1 compatibility/preservation gate documented in `docs/research/kdbx41-validation.md`.
- [x] Preflight KDBX 3/4 KDF resource caps before upstream key derivation and provide a size-bounded reader API; bounded GZip decompression and block-stream aggregation remain open in issue #15.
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
Build a minimal Android application that loads the Rust library through generated UniFFI bindings. Verify supported ABI packaging and lifecycle behavior before adding vault logic.

### Gate 2 — KDBX compatibility
Select a maintained KDBX implementation after dependency review. Test opening and saving fixtures created by KeePassXC and KeePassDX across supported KDBX versions and KDF/cipher combinations. Include password-only, keyfile, and KeePassXC-compatible HMAC-SHA1 challenge-response cases; explicitly reject unverified KeeChallenge sidecar compatibility claims.

### Gate 3 — YubiKey transport and challenge-response
Prototype NFC and USB transports separately using the documented Android SDK paths. Validate HMAC-SHA1 challenge-response semantics, APDU framing, Slot 2 behavior, touch/cancel handling, and cross-app database compatibility against official documentation, real hardware, and fixtures. Never write a slot or change a PIN in automated tests without explicit test-device safeguards.

### Gate 4 — additional applets and Android services
Add OATH, FIDO2, PIV, OpenPGP, Autofill, and Credential Manager as separately tested capabilities.

### Gate 5 — release security
Run dependency/license audits, threat-model review, Android permission review, reproducibility checks, and independent security testing.

## Rules for status updates

A feature moves to implemented only when code exists, relevant tests pass, and its supported scope is documented. CI green is necessary but does not establish cryptographic correctness or hardware interoperability.
