# Architecture

## Scope

Vaultweft is intended to be a single Android application combining local KDBX vault workflows with YubiKey smart-card capabilities. This document turns the initial architecture brief into boundaries that can be implemented and verified without assuming that every proposed crate or protocol adapter is usable.

## Trust and responsibility boundaries

- **Rust core:** vault lifecycle, parsing and serialization, cryptographic orchestration through vetted libraries, credential matching, protocol state, and secret lifetime management.
- **Android shell (Kotlin):** OS entry points only: NFC IsoDep, USB Host access, Storage Access Framework, Autofill, Credential Manager, lifecycle events, and rendering. It must not become a second source of security-sensitive state.
- **Hardware:** treated as a remote, fallible endpoint. Disconnects and malformed responses are expected failure modes.
- **Storage:** treated as untrusted and concurrently mutable. Writes must not silently overwrite external changes.
- **Network:** the intended Android application has no network permission. Peer-to-peer synchronization is delegated to user-controlled external tools such as Syncthing, not embedded networking.

The proposed 95/5 Rust/Kotlin split is a design direction, not a measurable acceptance criterion. Keep Kotlin minimal while allowing Android APIs to remain in their required platform layer.

## Dependency policy

The original brief names candidate crates including `keepass`, `uniffi`, `zeroize`, `secrecy`, `totp-rs`, `yubikey`, and FIDO2/OpenPGP libraries. Names in the brief are candidates, not an approved dependency bill of materials.

Before adoption, verify:
1. Current maintenance and release activity.
2. License compatibility and transitive dependency licenses.
3. Android/NDK and aarch64 support.
4. Protocol coverage and whether the crate supports the required transport abstraction.
5. Security advisories, unsafe-code exposure, and test coverage.
6. Whether a maintained upstream project already solves the same problem.

Do not hand-roll cryptography, KDBX internals, CTAP2, ASN.1, or APDU protocol machinery when a suitable maintained implementation exists. If no suitable library exists, document the gap and threat analysis before writing an adapter.

## FFI

UniFFI is the preferred Rust/Kotlin boundary, subject to a small proof-of-concept validating Android builds and callback semantics. Keep FFI contracts narrow, typed, versioned, and free of long-lived plaintext JVM strings. Do not freeze the initial four-object interface from the brief until actual Android transport and storage APIs have been prototyped.

## Secret handling

Secrets must have explicit ownership and bounded lifetimes. Prefer vetted zeroization containers and avoid unnecessary copies. A zeroization claim must account for FFI copies, allocator behavior, compiler guarantees, JVM/Android APIs, crash dumps, and clipboard behavior; do not claim complete erasure without evidence.

## KDBX and YubiKey correctness

The initial brief's proposed Slot 2 challenge construction and composite-key pipeline must be independently checked against KeePass/KeePassXC and YubiKey specifications and test vectors before implementation. Never infer interoperability from a successful local unit test alone.

## Storage and synchronization

Use SAF-compatible document operations and explicit optimistic-concurrency checks. Do not assume every SAF provider supports atomic rename or same-directory temporary files. Define provider capability handling and safe failure behavior before claiming crash-safe writes. External synchronization conflicts must be surfaced rather than overwritten.

## Android hardening

The release manifest must omit `INTERNET` and unnecessary network permissions. Add NFC, USB, Credential Manager, and Autofill integrations only in the phases where their behavior can be tested on supported Android versions and hardware.
