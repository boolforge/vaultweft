# Vaultweft

**Offline-first Android security vault with a Rust core.**

Vaultweft combines a local KeePass-compatible KDBX engine with planned YubiKey and Android credential integrations. The repository is being built incrementally; planned capabilities are not claims about the current implementation.

## Engineering principles

- Rust owns security-sensitive state and domain logic; Kotlin is limited to Android OS integration and presentation.
- Reuse maintained protocol and cryptography implementations. Do not write custom cryptographic primitives.
- Keep the dependency graph small and justify each dependency.
- No network permission, telemetry, analytics, or background network activity in the Android application.
- Treat hardware transport, storage, and OS callbacks as explicit trust boundaries.
- Verify behavior with tests and CI before describing a capability as supported.
- Prefer small, reviewable changes over speculative frameworks or premature abstractions.

## Current implementation

- Rust core parses KDB, KDBX 3 and KDBX 4, including tested KDBX 4.1 fixtures and upstream semantic regression cases.
- KDBX 4.1 writer code is test-only; production writes remain disabled pending unknown-field preservation and bounded decompression.
- A native Android Compose shell exists and uses Android's Storage Access Framework to select a document and inspect its display name/size. It does not read or decrypt the selected database yet.
- The Android manifest requests no INTERNET or broad storage permissions.
- The UniFFI bridge, Android vault session, YubiKey transports, Autofill and other applets remain unimplemented.

See:
- [Implementation status and verification gates](docs/implementation-status.md)
- [Android build and platform policy](docs/android-build.md)
- [Architecture and implementation boundaries](docs/architecture.md)
- [Security policy](SECURITY.md)
- [Threat model and release gates](docs/security/threat-model.md)
- [KDBX engine and KDBX 4.1 validation](docs/research/kdbx41-validation.md)
- [Dependency evaluation](docs/research/dependency-evaluation.md)
- [Android hardware integration spike](docs/research/android-hardware-spike.md)
- [YubiKey ecosystem audit](docs/research/yubikey-ecosystem-audit.md)
- [Security-key protocols and RustCrypto assessment](docs/research/security-key-and-crypto-ecosystem.md)
- [Bounded multi-agent engineering workflow](docs/engineering/bounded-multi-agent-workflow.md)
- [Bounded recurring maintenance and repair loop](docs/engineering/bounded-maintenance-loop.md)

## Development

Requirements: Rust stable, JDK 17, Android SDK platform 36 / Build Tools 36.0.0, and the committed Gradle wrapper.

~~~sh
./gradlew --no-daemon :app:testDebugUnitTest :app:assembleDebug
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
~~~

The Gradle wrapper pins Gradle 9.8.1 with a distribution SHA-256 checksum. The Android build is validated in GitHub Actions. Rust dependency policy is enforced separately by cargo-deny.
