# Security-key and cryptographic ecosystem assessment

Status: research and architecture constraints only. Nothing in this document means a hardware protocol, cryptographic primitive, Android integration, or device operation is implemented in Vaultweft.

## 1. Separate the security-key use cases

Vaultweft must model these as separate capabilities with separate interfaces, consent rules, and tests. A device may support several, but support for one does not imply support for another.

| Capability | Protocol / role | Vaultweft use | Must not be confused with |
|---|---|---|---|
| KeePass challenge-response | YubiKey HMAC-SHA1 challenge-response, as used by KeePass integrations | Optional KDBX composite-key factor | FIDO2, SSH, HOTP/TOTP |
| FIDO authenticator | CTAP2 over USB/NFC, WebAuthn/FIDO2 | Optional passkey/authenticator management only if a separate feature is deliberately scoped | KDBX key derivation or YubiOTP |
| SSH security-key keys | OpenSSH FIDO-backed `ed25519-sk` / `ecdsa-sk` | Possible future SSH key inventory / external-app handoff, not a KDBX unlock factor | Generic exportable SSH private keys |
| OTP | Yubico OTP, HOTP, TOTP, OATH | Separate OTP features, if implemented | HMAC challenge-response |
| Smart-card applications | PIV / OpenPGP over CCID or NFC where supported | Separate certificate/key-management integration | FIDO2 and OTP |
| Device transport | USB HID / CCID, NFC ISO-DEP / APDU | Android discovery and session transport | Authentication semantics |

**Security boundary:** the app should never silently substitute one protocol for another, treat device presence as proof of authentication, or turn a transport error / timeout / user cancellation into success. Every capability must report the protocol and operation that actually completed.

## 2. OpenSK: valuable reference, wrong integration target

Upstream: https://github.com/google/OpenSK

OpenSK is an implementation of a FIDO2/CTAP authenticator in Rust. Its `libraries/opensk` crate exposes the protocol implementation independently of a specific board and parameterizes it over an `Env` trait providing storage, randomness, cryptography, user presence, and clock services. Its test environment can process CTAPHID packets on a desktop.

That makes it useful for:
- understanding CTAP2 state transitions and CTAPHID framing;
- studying explicit user-presence and environment boundaries;
- learning how a protocol core can be separated from board-specific I/O;
- deriving test vectors / malformed-packet and state-machine test ideas.

It is **not** an Android client library for talking to a YubiKey, and it does not implement KeePass HMAC-SHA1 challenge-response. It is an authenticator implementation intended for compatible embedded boards / Wasefire, not a generic host-side USB/NFC device driver.

OpenSK explicitly describes itself as a proof-of-concept / research platform, not for daily use. The `develop` branch tracks the current CTAP specification but is not FIDO certified; a prior CTAP 2.0 version was certified. Do not vendor its firmware, copy its protocol implementation into the app, or treat its certification history as certification of Vaultweft.

Useful sources:
- https://github.com/google/OpenSK/blob/develop/README.md
- https://github.com/google/OpenSK/blob/develop/libraries/opensk/README.md
- https://github.com/google/OpenSK/blob/develop/libraries/opensk/src/lib.rs
- https://github.com/google/OpenSK/blob/develop/libraries/opensk/Cargo.toml

## 3. SSH security keys: a separate, strong use case

GitHub's SSH security-key support documents OpenSSH key types `ed25519-sk` and `ecdsa-sk`. The private key material is generated and retained by the security key; the local SSH key file is a reference/handle, not an exportable copy of the private key. Remote SSH operations require user presence (a physical touch) for each operation in the described flow.

This supports the design principle that sensitive private keys should remain on the device and that user presence is an explicit authorization event. It does **not** mean Vaultweft should implement SSH itself or reuse an SSH key as a KDBX key component.

Potential future feature: display metadata for externally managed SSH security-key identities and provide a safe handoff to Android/OpenSSH clients. Do not store private SSH key material, PINs, or authenticator secrets in Vaultweft. Do not claim that every Android YubiKey transport or OpenSSH build supports the same FIDO SSH flow.

Operational boundary for unattended automation: a physical-touch SSH key is appropriate for human-controlled production access, but not for a headless CI runner or coding agent that must push without a person present. Keep the agent plane separately bounded with short-lived/scoped credentials, least privilege, sandboxing, explicit approval for sensitive actions, and revocation. A hardware key also does not neutralize stolen session cookies, exposed PATs, prompt injection, endpoint malware, or vendor-side metadata leaks; those require independent controls. This is especially important if Vaultweft later adds repo/agent workflows.

Sources:
- https://blog.github.com/engineering/platform-security/security-keys-supported-ssh-git-operations/
- https://docs.github.com/en/authentication/connecting-to-github-with-ssh/generating-a-new-ssh-key-and-adding-it-to-the-ssh-agent
- https://flaviocopes.com/hardware-security-keys/
- https://blog.github.com/changelog/2021-05-10-ssh-authentication-with-security-keys/

## 4. RustCrypto: choose crates by role and exact release

RustCrypto is a collection of separate crates and traits, not one monolithic cryptography dependency. Keep the production dependency set small and select only the primitives required by the chosen KDBX engine and the Vaultweft-specific boundary code.

Source-level manifest checks at research time:

| Component | Exact observed upstream manifest | Declared MSRV | Assessment |
|---|---:|---:|---|
| `argon2` published 0.5.3 | crates.io/docs.rs release 0.5.3 | 1.65 | Plausible Argon2id candidate compatible with Rust 1.89 MSRV; pin and test exact release. |
| `argon2` upstream branch | 0.6.0 | 1.87 | Compatible with the proposed Rust 1.89 MSRV; probe exact host and Android builds. |
| `chacha20poly1305` upstream branch | 0.11.0 | 1.85 | Plausible AEAD candidate; verify target builds and exact crate artifact. |
| `aes-gcm` upstream branch | 0.11.1 | 1.85 | Plausible AEAD candidate; verify target builds and exact crate artifact. |
| `aes` upstream branch | 0.9.4 | 1.89 | Low-level block cipher only; do not use directly for application encryption and it matches the proposed Rust 1.89 MSRV floor. |

MSRV decision: raise the workspace from Rust 1.85 to 1.89 to admit the current upstream KeePass source line and modern RustCrypto candidates. Keep the toolchain channel on stable for current compiler fixes; CI separately checks the declared 1.89 floor and stable. The RustCrypto password-hashes repository README describes Argon2 0.6.0 / Rust 1.87, while older published 0.5.3 metadata declares Rust 1.65. These are different release lines. Do not copy the repository's current MSRV onto the old crate, or assume old crate metadata describes current upstream.

Never use low-level AES or Poly1305 building blocks directly for Vaultweft data encryption. Prefer a reviewed AEAD construction and its high-level API. Keep format-specific KDBX KDF and cipher behavior in the KDBX engine; do not replace KDBX's specified derivation with Argon2 merely because Vaultweft uses Argon2 for a separate format or future feature.

Sources:
- https://github.com/RustCrypto/password-hashes
- https://github.com/RustCrypto/AEADs
- https://github.com/RustCrypto/traits
- https://crates.io/crates/argon2/0.5.3
- https://docs.rs/crate/argon2/0.5.3/source/Cargo.toml
- https://github.com/RustCrypto/password-hashes/blob/master/argon2/Cargo.toml
- https://github.com/RustCrypto/AEADs/blob/master/chacha20poly1305/Cargo.toml
- https://github.com/RustCrypto/AEADs/blob/master/aes-gcm/Cargo.toml

## 5. Android architecture and acceptance gates

Keep protocol logic, transport, and user authorization separate:

1. **Capability registry:** reports discovered transport and supported applications/capabilities only after querying the device; no inferred support from vendor/model strings.
2. **Transport adapters:** USB/NFC session lifecycle, cancellation, timeout, serialized access, detach/reconnect, and APDU/HID framing. Android owns permission and lifecycle integration.
3. **Protocol adapters:** distinct YubiOTP HMAC-SHA1, CTAP2, OATH, PIV, and OpenPGP modules. No shared "generic key operation" that hides semantic differences.
4. **Core boundary:** accept only typed results and opaque handles; never expose PINs, OTP seeds, private keys, or device session objects through UniFFI.
5. **UI authorization:** explain the exact action and expected user-presence gesture before requesting it. Device touch is not interchangeable with user consent in the app.
6. **Audit-safe diagnostics:** protocol name, operation category, duration, and sanitized error class only. Never log APDU payloads, CTAP client data, OTPs, secrets, PINs, key material, or decrypted KDBX content.

Minimum test matrix before any hardware feature is called implemented:
- protocol-specific positive vectors and negative vectors;
- wrong challenge / wrong key / unsupported algorithm;
- cancellation, timeout, disconnect during exchange, and device removal;
- replay and stale-session handling where protocol semantics require it;
- repeated concurrent requests serialized per physical device;
- no secret material in logs, crash reports, or FFI errors;
- USB and NFC tested separately on supported Android versions and actual hardware;
- interoperability against the named KeePass/YubiKey clients for the exact KDBX challenge-response flow.

## 6. Decisions

- OpenSK: research/reference only; no dependency or vendoring.
- RustCrypto: approved as a candidate source for narrowly scoped primitives, subject to exact release pinning, Cargo.lock, license/source audit, MSRV, Android ARM64 CI, and test vectors.
- SSH security keys: separate future capability; not part of KDBX unlock.
- YubiKey challenge-response: prioritize this as the first hardware-backed KDBX factor, but only through the exact KeePass-compatible HMAC-SHA1 semantics and dedicated interoperability tests.
- No production crypto dependency is added by this research document.
