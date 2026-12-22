# KDBX engine reuse comparison

**Status:** candidate triage; no engine selected or integrated  
**Date:** 2026-12-22  
**Decision scope:** reuse maintained KDBX implementations; do not build a second parser or cryptographic stack.

## Verified upstream facts

The GitHub repository [sseemayer/keepass-rs](https://github.com/sseemayer/keepass-rs) is a distinct project publishing the crate named `keepass`, not the similarly named docs.rs package `keepass-rs` / library `keepass_rs`.

At inspected upstream commit `4abbda8b4c2610695b421f5101098000c1fd349f` (2026-12-14), its root `Cargo.toml` declares:

- package: `keepass`
- license: MIT
- `rust-version = "1.89"`
- default features are empty
- optional features: `save_kdbx4`, `challenge_response`, `_merge`, `totp`, and `serialization`
- `challenge_response` pulls a separate crate configured with the `nusb` feature; this is not evidence of Android NFC or USB support.

The manifest at that commit contains a placeholder package version, so it is not itself a published release manifest. Do not infer the current crates.io version or the MSRV of older published versions from this source snapshot. Earlier research surfaced a published `keepass` 0.13.20 manifest declaring Rust 1.85.1, but that exact published artifact must be independently re-fetched and pinned before use. The workspace currently declares Rust 1.85 and the toolchain file says `stable`; no exact Rust patch version is pinned.

The separate docs.rs package `keepass-rs` 0.2.0 / library `keepass_rs` still has unresolved repository provenance. A local unpublished wrapper in `aivanovski/keepassvault` also uses package name `keepass-rs` and library name `keepass_rs`, but depends on `keepass = 0.13.19`; it is not proof of the docs.rs package's source identity.

## Candidate status

| Candidate | Current disposition |
|---|---|
| docs.rs `keepass-rs` 0.2.0 | Do not add until crates.io metadata, source archive checksum, repository, maintainers, license and MSRV are verified. |
| upstream `keepass` 0.13.20 | Possible isolated spike only after re-fetching the exact published manifest and dependency graph. |
| current upstream `keepass` source | Rust 1.89 requirement conflicts with the workspace's Rust 1.85 declaration. Do not silently raise MSRV. |
| `kplib` 0.31.0 | Fork candidate; needs source diff, manifest, MSRV, license, tests and Android/aarch64 audit. |
| `keepassxcr` 0.3.1 | Earlier research found Rust 1.88+ and an early-development warning; not an immediate adoption candidate. |

## Next implementation gate

1. Resolve exact crate identity and published artifact metadata.
2. Select a release whose declared MSRV is compatible with an explicitly chosen toolchain.
3. Generate a real `Cargo.lock` with Cargo; never hand-author dependency checksums or transitive package entries.
4. Run `cargo deny check`, upstream tests and Vaultweft tests on the exact locked graph.
5. Build for host and Android `aarch64-linux-android`.
6. Add a narrow Rust facade that keeps the upstream KDBX model inside Rust.
7. Test independent KDBX 3.1 and 4.0 fixtures, wrong credentials, malformed/truncated files and protected fields before exposing unlock to Android.

## Integration guardrails

- No handwritten KDBX parser, XML serializer, AES-KDF, Argon2 or inner-stream crypto while a suitable upstream engine is being evaluated.
- No silent format upgrade on save.
- No plaintext credentials in logs or broad serialized DTOs.
- Keep KeePassXC YubiKey HMAC-SHA1 challenge-response distinct from FIDO2 hmac-secret, PIV, OpenPGP and OATH.
- A successful compile is not interoperability evidence.
- No dependency is approved by this document; no code, build, Android runtime or hardware behavior is claimed.

## Sources inspected

- Upstream repository: https://github.com/sseemayer/keepass-rs
- Exact inspected manifest commit: https://github.com/sseemayer/keepass-rs/blob/4abbda8b4c2610695b421f5101098000c1fd349f/Cargo.toml
- Android integration reference: https://github.com/aivanovski/keepassvault
- Candidate package page: https://crates.io/crates/keepass
- Distinct docs.rs package: https://docs.rs/keepass-rs/0.2.0/keepass_rs/

**Evidence boundary:** source-manifest inspection only. No crate has been integrated, compiled, audited, fuzzed, or proven compatible with Vaultweft. The next code change must follow exact release verification and lockfile generation, not substitute documentation for a build.
