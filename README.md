# Vaultweft

**Offline-first Android security vault with a Rust core.**

Vaultweft aims to bring a local KDBX password vault and YubiKey smart-card workflows into one open-source Android application. The project is being built incrementally; planned capabilities are not claims about the current implementation.

## Engineering principles

- Rust owns security-sensitive state and domain logic; Kotlin is limited to Android OS integration and presentation.
- Reuse maintained protocol and cryptography implementations. Do not write custom cryptographic primitives.
- Keep the dependency graph small and justify each dependency.
- No network permission, telemetry, analytics, or background network activity in the Android application.
- Treat hardware transport, storage, and OS callbacks as explicit trust boundaries.
- Verify behavior with tests and CI before describing a capability as supported.
- Prefer small, reviewable changes over speculative frameworks or premature abstractions.

## Intended capabilities

The architecture targets KDBX 3.x/4.x vault compatibility, YubiKey NFC and USB transport, OTP challenge-response, OATH, FIDO2/CTAP2, PIV, OpenPGP, Android Autofill/Credential Manager, and safe local storage. These are roadmap items until implemented and tested.

## Repository status

This repository is at the bootstrap stage. The initial Rust workspace and CI establish a testable foundation; no vault, cryptographic, YubiKey, or Android functionality is implemented yet.

See:
- [Architecture and implementation boundaries](docs/architecture.md)
- [Implementation status and verification gates](docs/implementation-status.md)
- [Security policy](SECURITY.md)
- [Threat model and release gates](docs/security/threat-model.md)
- [Dependency evaluation: KDBX, UniFFI and YubiKey](docs/research/dependency-evaluation.md)
- [Android hardware integration spike](docs/research/android-hardware-spike.md)
- [KDBX engine reuse comparison](docs/research/kdbx-engine-comparison.md)
- [YubiKey and hardware-key ecosystem audit](docs/research/yubikey-ecosystem-audit.md)
- [Security-key protocols and RustCrypto assessment](docs/research/security-key-and-crypto-ecosystem.md)
- [Bounded multi-agent engineering workflow](docs/engineering/bounded-multi-agent-workflow.md)
- [Bounded recurring maintenance and repair loop](docs/engineering/bounded-maintenance-loop.md)

## Development

Requirements: the Rust stable toolchain and Cargo.

```sh
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

The workspace currently has no third-party Rust dependencies. Add dependencies only after checking maintenance, license, feature flags, platform support, and whether an existing project component can be reused.
