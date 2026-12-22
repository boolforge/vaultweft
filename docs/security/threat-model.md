# Threat model

**Status:** design baseline; controls are requirements, not claims about implemented behavior.  
**Date:** 2026-12-22  
**Scope:** offline-first Android password vault with KDBX files and optional YubiKey-backed operations.

## Security objectives

1. Prevent disclosure of vault contents and key material to other apps, storage providers, logs, crash reports, backups, and unintended UI surfaces.
2. Prevent unauthorized vault unlock, modification, rollback, or silent corruption.
3. Preserve integrity when reading untrusted KDBX files and communicating with external hardware.
4. Make lock state and authentication outcomes explicit; fail closed on ambiguous or partial operations.
5. Keep network access absent from the app unless a separately reviewed requirement changes that invariant.

## Assets

| Asset | Examples | Required handling |
|---|---|---|
| Vault plaintext | Entries, notes, attachments, custom fields | Keep exposure windows short; never log; clear transient buffers where feasible. |
| User credentials | Master password, keyfile bytes, derived composite keys | Do not persist in preferences, logs, analytics, intents, or crash metadata. |
| Derived secrets | KDF output, encryption/MAC keys, challenge-response-derived material | Keep inside Rust core where possible; minimize copies and FFI crossings. |
| Hardware credentials | YubiKey PINs, OATH secrets, PIV/OpenPGP operations, OTP responses | Use platform SDK prompts and device operations; never log APDUs or responses. |
| Vault files | Current database, temporary writes, backups, conflict copies | Atomic replacement; integrity checks; no silent overwrite of divergent data. |
| User-visible secrets | Clipboard, Autofill, screenshots, notifications | Explicit policy, short lifetimes, and platform-appropriate protections. |
| Build and release artifacts | Native libraries, APK/AAB, dependency graph, signing material | Reproducible build inputs; protected signing; verify provenance and permissions. |

## Adversaries and failure sources

- A malicious or compromised application attempting to read exported files, shared storage, clipboard contents, or exported Android components.
- A person with temporary physical access to a locked or unlocked device.
- A malicious or malformed KDBX file intended to exploit parsers, decompression, XML handling, or resource exhaustion.
- A hostile or faulty document provider / sync provider returning stale, truncated, substituted, or conflicting data.
- A malicious USB/NFC device or a device impersonating an expected hardware token.
- A compromised dependency, build action, release artifact, or developer workstation.
- Accidental disclosure through logs, telemetry, crash reporting, screenshots, accessibility surfaces, or debug builds.
- Device compromise (root, kernel compromise, unlocked boot chain) that defeats application-level isolation.

## Trust boundaries

1. **Android UI ↔ Rust core:** Treat all incoming values as untrusted. Keep the FFI surface narrow, typed, and versioned. The UI must not decide cryptographic validity or authenticated state.
2. **App ↔ Storage Access Framework/document provider:** Treat file names, metadata, lengths, contents, and write results as untrusted. Verify content before accepting it; use temp-write/flush/replace patterns only where the provider supports them.
3. **App ↔ YubiKey SDK/device:** Treat discovery, transport, status words, user-presence, and operation results as fallible. Bind the response to the exact operation and challenge; never interpret mere device presence as authentication.
4. **App ↔ Android system services:** Credential Manager, Autofill, clipboard, NFC, USB permissions, and lifecycle callbacks are platform boundaries with independent permission and lifetime rules.
5. **Source ↔ build/release pipeline:** Workflow definitions, action revisions, toolchains, dependency resolution, and signing artifacts are part of the trusted computing base.

## Required controls before feature release

### Core and file parsing

- Enforce bounded input sizes, nesting depth, decompressed size, and parsing work; reject malformed structures without panics or partial acceptance.
- Use maintained, reviewed cryptographic primitives; do not design custom ciphers, KDFs, MACs, or protocol encodings.
- Verify format authentication/integrity before exposing plaintext.
- Make unsupported KDFs, cipher modes, or format versions explicit errors; never silently downgrade.
- Test malformed files, truncation, wrong credentials, corrupted authentication tags, resource exhaustion, and independent KeePass interoperability.
- Do not claim KDBX4.1 write support until round-trip fixtures and cross-implementation tests pass.

### Secret handling and state

- Keep lock/unlock transitions in the Rust core; no UI-only boolean may represent an unlocked vault.
- Use zeroization facilities where supported, while documenting that copies in registers, allocator internals, OS memory, or hardware cannot be guaranteed erased.
- Avoid long-lived global secret caches. Define ownership and lifetime for every FFI buffer and object.
- Redact all sensitive values from errors, debug formatting, traces, and test output.
- Auto-lock on configured inactivity and relevant lifecycle transitions; test process death, backgrounding, screen lock, and interrupted operations.
- Treat screenshots, clipboard, notifications, and Autofill as separate disclosure surfaces with explicit policy.

### Hardware operations

- Separate CCID, FIDO HID, OTP HID, and NFC paths; do not assume one transport implies another.
- Require explicit operation intent and verify the returned result for that exact challenge/request.
- Never store a YubiKey PIN or secret in application preferences.
- Handle disconnect, timeout, cancellation, wrong PIN, retry counters, unsupported firmware, and user denial as distinct failure states.
- Test with real devices and independent reference tools before claiming support for any YubiKey application.

### Storage, sync, and recovery

- Never overwrite the last known-good vault before a complete new copy has been written and validated.
- Detect concurrent modifications using content identity and metadata; surface conflicts rather than silently selecting a winner.
- Preserve recoverable conflict copies and provide explicit user choice.
- Test providers that do not support atomic rename or reliable flush semantics; adapt the write protocol instead of assuming filesystem behavior.
- Do not add a background network client or embedded sync service under the offline-first invariant.

### Supply chain and release

- Pin Rust dependencies through Cargo.lock and review licenses, maintenance, MSRV, feature flags, and transitive dependencies.
- Pin GitHub Actions to immutable commit SHAs before production release; review action updates deliberately.
- Keep CI permissions least-privilege and avoid exposing secrets to pull-request code.
- Separate debug/test artifacts from release artifacts; verify release signatures and provenance.
- Add dependency auditing and secret scanning after the baseline pipeline is stable, with findings triaged rather than blindly auto-fixed.

## Residual risks and explicit limits

- A rooted or kernel-compromised Android device can observe process memory, input, and UI; application-level controls cannot fully defend against it.
- Zeroization is best-effort at application level, not proof that every physical memory copy disappears.
- A YubiKey protects only the operations and secrets actually bound to it; it does not automatically make the whole vault or Android device secure.
- Third-party document/sync providers may retain historical copies or expose metadata outside Vaultweft's control.
- Offline operation reduces network attack surface but does not remove malicious-file, USB/NFC, dependency, or physical-access risks.

## Release gate

A control is not considered implemented because it appears in this document. Each release claim must point to code, automated tests, device/interop evidence where relevant, and a documented residual-risk decision.
