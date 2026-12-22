# KDBX engine reuse comparison

**Status:** candidate triage; no engine selected or integrated  
**Date:** 2026-12-22  
**Decision scope:** avoid implementing KDBX parsing, serialization, KDFs, XML, merge, repair, or OTP from scratch when a suitable maintained library already provides them.

## Finding that changes the previous shortlist

There are multiple distinct crates in this space. The docs.rs package `keepass-rs` exposes the library crate `keepass_rs`; it is not the `keepass` package published from `sseemayer/keepass-rs`. The docs.rs page for `keepass-rs` identifies a crates.io owner/team label (`keepass-rs`) but does not expose a source repository URL in the reviewed metadata. GitHub repository search surfaced `sseemayer/keepass-rs`, but that repository publishes a different package named `keepass` with library name `keepass`; it is not evidence of the `keepass-rs` / `keepass_rs` package's provenance. Do not conflate them or infer upstream ownership from the similar names. Until crates.io metadata and the exact 0.2.0 source archive establish the repository, maintainers and checksum, `keepass_rs` remains the preferred *candidate to investigate*, not a dependency that can safely be pinned.

### Additional source-level identity check (2026-12-22)

A separate Android project, [aivanovski/keepassvault](https://github.com/aivanovski/keepassvault), contains a local Rust package at `keepass-rs/Cargo.toml` with:

- `name = "keepass-rs"`, `version = "0.1.0"`, and `publish = false`;
- `[lib] name = "keepass_rs"` and crate types `cdylib` + `rlib`;
- a direct dependency on `keepass = { version = "0.13.19", features = ["save_kdbx4"] }`;
- JNI/protobuf/Android-oriented integration dependencies.

This proves that **one Android application uses the Rust library name `keepass_rs` for its own unpublished JNI wrapper**. It does not identify the source repository of the distinct docs.rs package `keepass-rs` 0.2.0. The wrapper's Cargo.toml is application-owned code and must not be added as a crates.io dependency. It is a useful architectural reference only; its code, security, license compatibility, and tests have not been audited for reuse.

The Android project is Apache-2.0 at repository level and was updated to app version 2.2.0 in a commit dated 2026-11-18; this is project activity evidence, not proof that the local wrapper is independently maintained or security-reviewed. Its current checked-in wrapper manifest still pins `keepass` 0.13.19. We have not established that version's MSRV or Android target compatibility for Vaultweft.

A separate crates.io/docs.rs inspection surfaced `keepass` 0.13.20, whose published `Cargo.toml.orig` declares `rust-version = "1.85.1"`, MIT, and the same upstream repository. That is a more realistic MSRV candidate than current upstream (Rust 1.89), but it still requires moving the pinned toolchain from 1.85.0 to at least 1.85.1 if the repository currently pins the former. The Android reference app uses 0.13.19, not 0.13.20; do not infer Android compatibility from that alone. The older 0.13.20 dependency graph must be checked independently for advisories, licenses, target-specific dependencies and KDBX fixtures.

The separate upstream [sseemayer/keepass-rs](https://github.com/sseemayer/keepass-rs) repository is identifiable and active: its latest inspected commit is `4abbda8b4c2610695b421f5101098000c1fd349f` (2026-12-14), with a verified GitHub signature. Its manifest declares package/library `keepass`, MIT, and Rust 1.89. The current manifest also exposes optional `save_kdbx4`, `challenge_response`, `_merge`, and `totp` features. This makes its current line incompatible with Vaultweft's declared Rust 1.85 MSRV unless the workspace MSRV is deliberately raised; do not silently change the MSRV just to fit a candidate.

**Updated conclusion:** there are now three identities that must remain separate in all future research:
1. docs.rs package `keepass-rs` 0.2.0 / library `keepass_rs`: provenance unresolved;
2. aivanovski/keepassvault's unpublished local package `keepass-rs` 0.1.0 / library `keepass_rs`: JNI wrapper around `keepass` 0.13.19, reference only;
3. sseemayer/keepass-rs package `keepass`: identifiable upstream, current manifest requires Rust 1.89.

The published `keepass_rs` 0.2.0 documentation describes:
- KDB and KDBX 3.1 / 4.0 support.
- A platform-independent model and crypto/KDF layer.
- Reader and writer APIs.
- Database merge, integrity/repair, search, XML and streaming modules.
- OTP model/calculator APIs.
- A stated byte-for-byte compatibility target with KeePassDX 4.4.3.
- A streaming open path that buffers the 12-byte signature before handing the stream to the format reader.

These are unusually broad reuse opportunities. They are documentation claims, not proof of security, complete KDBX semantics, interoperability with KeePassXC, or Android suitability. The crate's release page and source repository/maintainer metadata, MSRV, license, dependency graph, unsafe usage, advisories, test corpus and release cadence still require direct verification before adoption.

## Candidate comparison

| Candidate | Documented scope | Advantages for Vaultweft | Gaps / reasons not to adopt blindly |
|---|---|---|---|
| `keepass_rs` 0.2.0 (package `keepass-rs`) | KDB/KDBX 3.1 and 4.0; reader/writer; merge; repair/integrity; search; XML; OTP; platform-independent | Potentially reuses far more than a parser and may eliminate substantial bespoke model, merge and repair code. Streaming reader is relevant to SAF-backed inputs. | No KDBX4.1 support established by the docs. The advertised KeePassDX 4.4.3 byte-compatibility target is not a KeePassXC interoperability result. Need verify project identity, provenance, maintainer activity, license, MSRV, dependency graph, Android/aarch64 build, security posture and fixtures. |
| `keepass` 0.18.9 (repository `sseemayer/keepass-rs`) | KDB, KDBX3 and KDBX4 parsing; experimental KDBX4.1 writing; optional challenge-response, TOTP and serialization features; optional merge example | Clearly identifiable upstream project; MIT; documented parser and developer utilities. Its feature-gated code may be reusable for specific capabilities. | Current upstream manifest declares Rust 1.89, above this workspace's 1.85 floor. KDBX4.1 writing is experimental. Challenge-response is an optional feature backed by a separate `challenge_response` dependency configured with `nusb`; that does not establish Android NFC/USB support. Merge is behind a non-default `_merge` feature. Do not equate parse support with a complete vault engine. |
| `keepass` 0.13.20 (same upstream repository, older published line) | KDB/KDBX3/KDBX4 parser; feature-gated KDBX4 writer, challenge-response, TOTP and serialization | Published manifest explicitly declares Rust 1.85.1 and MIT. This is a plausible isolated compatibility-spike candidate without immediately raising to Rust 1.89. The Android app `aivanovski/keepassvault` independently pins 0.13.19. | Requires at least Rust 1.85.1, so the current exact toolchain pin must be checked/adjusted. No Android/aarch64 build, KDBX fixture interoperability, security audit or feature semantics established. It is an older line than current upstream and must not be adopted without advisory/dependency review and an upgrade policy. |
| `kplib` 0.31.0 (repository `pepa65/keepass-rs`, `new` branch) | KDB/KDBX3/KDBX4 parser and KDBX4.1 writer; described by its docs as a security-hardened, dressed-down fork of `sseemayer/keepass-rs` for `kptui`. | A fork is not automatically more secure. Need source diff, exact manifest/MSRV, test coverage, maintenance and Android/aarch64 build audit. Its scope is narrower than a full app vault API; no KDBX4.1 compatibility claim should be accepted without cross-app fixtures. |
| `keepassxcr` 0.3.1 | Rust KeePassXC CLI reimplementation and KDBX 3.1/4.x read/write library; CLI-compatible; pure Rust cryptography (no C bindings). | A useful behavior/reference candidate for KeePassXC compatibility. | Published README describes it as early development and warns to keep backups; requires Rust 1.88+, above this workspace's 1.85 floor. Needs direct source, manifest, dependency and fixture audit; not suitable for immediate adoption. |

## Recommended reuse-first evaluation

1. **Identify `keepass_rs` precisely.** Record the crates.io package metadata, repository URL, owner/maintainers, release dates, license expression, rust-version/MSRV and source archive checksum. Confirm that the docs.rs 0.2.0 artifact corresponds to the repository being reviewed. The GitHub search performed on 2026-12-22 did not establish that mapping.
2. **Run an isolated compatibility spike for `keepass = "=0.13.20"`.** First verify the repository's exact pinned toolchain. If it is Rust 1.85.0, decide explicitly whether 1.85.1 is acceptable; do not let Cargo silently select a newer toolchain. Generate and commit a real workspace lockfile, run `cargo deny check`, then build/test on host and Android `aarch64-linux-android`. No dependency should reach main before all checks pass.
3. **Audit the exact published source.** Inspect Cargo.toml and Cargo.lock, transitive cryptography/KDF crates, default features, `unsafe`, panic paths, bounds on file sizes/decompression/XML, and whether secret-bearing values implement or deliberately avoid Debug/Clone.
4. **Run the crate's own tests unchanged.** Preserve their output and toolchain details. Do not patch a failing upstream test just to make the candidate look acceptable.
5. **Build a small adapter spike in a separate branch.** Keep the third-party model as the internal KDBX engine initially; do not mirror every Entry/Group/OTP type into a second Vaultweft model. Add only a narrow boundary where Vaultweft needs policy or lifecycle ownership.
6. **Use independent fixtures.** Open and save known-good KDBX 3.1 and 4.0 databases from KeePassDX and KeePassXC; test password, keyfile and composite credentials, wrong keys, malformed/truncated files, protected fields, attachments, history, custom icons/data, and KDF variants. Reopen outputs in both reference applications.
7. **Test merge separately.** Verify UUID identity, deletion/tombstone semantics, history, conflicting field edits, attachment changes, and deterministic conflict reporting. Never let a library's merge API silently choose a winner until those semantics are demonstrated.
8. **Only then select one engine.** Keep alternatives out of the production dependency graph. If the distinct docs.rs `keepass-rs` package is conclusively identified and passes the audit, prefer reusing its model, file I/O, merge, repair and OTP code over building equivalent Vaultweft subsystems. Otherwise compare the verified `keepass` candidates directly with `kplib` and `keepassxcr` before selecting one. Do not add two KDBX engines to production.

## Staged integration policy

Vaultweft should be an integration and policy layer, not a second KeePass implementation. Adopt one capability at a time and keep each stage independently revertible:

- **Stage A — dependency identity:** exact crate/repository identity, immutable version, license, MSRV, checksum, dependency tree and maintenance evidence. No runtime dependency until this gate passes.
- **Stage B — KDBX read-only:** use the upstream reader and upstream data model directly behind a small Vaultweft facade. Add fixture-based open/deny tests; no duplicate XML/KDBX parser or crypto.
- **Stage C — key composition:** connect password/keyfile and only then KeePassXC-compatible YubiKey challenge-response through a narrow adapter. Test known vectors and external fixtures; do not assume the crate OTP helper implements KeePassXC semantics.
- **Stage D — safe writes:** use upstream writer; test round-trip and reopen in KeePassXC/KeePassDX, atomic replacement and interrupted writes before enabling editing.
- **Stage E — merge/repair/search/OTP:** expose upstream capabilities one by one after semantic tests. Keep conflict policy and Android lifecycle in Vaultweft, not copied engine internals.
- **Stage F — Android integration:** bind the Rust facade through UniFFI; keep Android SAF, USB/NFC, permissions and lifecycle in Kotlin. Do not expose third-party engine types as a long-lived public app API.

At every stage, pin exact versions in `Cargo.toml`/`Cargo.lock`, run upstream and Vaultweft tests, record the test evidence, and update `docs/implementation-status.md`. A passing compile is not interoperability evidence. A failed gate means pause or choose another maintained crate, not silently fork or reimplement the subsystem.

## Architecture guardrails

- Do not implement KDBX parsing, XML serialization, AES-KDF, Argon2, inner stream ciphers, merge, or repair in Vaultweft while a suitable reviewed upstream implementation is being evaluated.
- Do not fork or copy upstream code merely to rename types. Prefer a version-pinned dependency and a thin adapter; fork only for a documented upstream blocker and maintain a minimal patch set.
- Keep KeePassXC-compatible YubiKey HMAC-SHA1 key composition outside the KDBX engine until its exact integration point is proven by fixtures. Do not assume any candidate's OTP feature implements KeePassXC's YubiKey master-key transformation.
- A library's internal crypto implementation is part of the security-critical code being adopted. Reuse reduces handwritten code, not the need for review, test vectors, fuzzing and interoperability testing.
- Preserve the current app invariant: no network permission or embedded network client.

## Evidence consulted

- `keepass_rs` 0.2.0 docs: https://docs.rs/keepass-rs/0.2.0/keepass_rs/
- `keepass_rs` source overview: https://docs.rs/keepass-rs/0.2.0/src/keepass_rs/lib.rs.html
- `keepass` 0.18.9 docs: https://docs.rs/keepass/0.18.9/keepass/
- `keepass` crate source manifest: https://github.com/sseemayer/keepass-rs/blob/master/Cargo.toml
- `kplib` 0.31.0 docs and upstream fork: https://docs.rs/kplib/latest/keepass/ and https://github.com/pepa65/keepass-rs/tree/new
- `keepassxcr` 0.3.1: https://crates.io/crates/keepassxcr
- `keepassxcr` crate: https://crates.io/crates/keepassxcr

**Evidence boundary:** documentation establishes advertised scope only. No candidate has been integrated, audited, or proven compatible with Vaultweft's complete requirements. The `keepass-rs` docs.rs crate's source provenance remains unresolved and is a blocker, not an administrative detail. The correct next action is to resolve that exact crate before adding it; the similar `keepass` crate is not a substitute under the same name.


### Android implementation reference audit: aivanovski/keepassvault

The Android reference project provides a concrete integration example, but its wrapper should **not** be imported wholesale:

- Repository license metadata identifies the project as Apache-2.0. Its local Rust package is `keepass-rs` 0.1.0 with `publish = false`; its library target is named `keepass_rs` and emits both `cdylib` and `rlib`.
- Its manifest pins `keepass = 0.13.19` with `save_kdbx4`, plus `jni`, `prost`, `chrono`, `uuid`, `log`, and `rust-argon2`. This is evidence of a working design direction, not evidence that every dependency is needed or suitable for Vaultweft.
- Its Android build script targets `arm64-v8a` (plus armeabi-v7a and x86_64) at Android API 26; the Android library module declares minSdk 26 and compileSdk 36. No build was run by this audit.
- Its bridge is stateless JNI and serializes the full database model through Protocol Buffers between Kotlin and Rust. That creates a large duplicated schema and additional in-memory copies. The key protobuf carries an optional plaintext password string and key bytes; the wrapper converts these into `DatabaseKey`. Vaultweft should avoid carrying plaintext credentials through a general-purpose serialized DTO and should keep the upstream KDBX model inside Rust.
- The wrapper's `encode.rs` forcibly changes KDB, KDBX2, KDBX3, and KDBX4.0 databases to KDBX4.1 before saving. This is a compatibility policy decision, not a harmless serialization detail; it can change output format on save and must not be copied without explicit product policy and cross-application fixture tests.
- The JNI entrypoints use `#[unsafe(no_mangle)]`. Vaultweft's workspace currently forbids unsafe code. JNI implementation details therefore cannot be copied into the core crate; a safe UniFFI boundary is the preferred direction, with any unavoidable FFI unsafe code isolated to a tiny reviewed boundary crate.
- The source uses a custom protobuf schema for the entire database. That may be acceptable for its existing application architecture, but it is unnecessary if Vaultweft keeps `keepass::Database` and related model types on the Rust side and exposes only narrow operations and immutable view DTOs.

**Decision:** use this project as an Android build and JNI integration reference only. Reuse the published `keepass` crate directly after the MSRV/dependency/fixture gate; do not adopt the local unpublished `keepass_rs` wrapper or its protobuf schema. The wrapper's error mapping, secret lifetime, full database serialization, and forced KDBX4.1 conversion require a separate security/compatibility audit before any code reuse.

Source files inspected at commit `a65b892defd64a6be5622682f6a5dd3361d185f7`:
- https://github.com/aivanovski/keepassvault/blob/a65b892defd64a6be5622682f6a5dd3361d185f7/keepass-rs/Cargo.toml
- https://github.com/aivanovski/keepassvault/blob/a65b892defd64a6be5622682f6a5dd3361d185f7/keepass-rs/src/lib.rs
- https://github.com/aivanovski/keepassvault/blob/a65b892defd64a6be5622682f6a5dd3361d185f7/keepass-rs/src/converter.rs
- https://github.com/aivanovski/keepassvault/blob/a65b892defd64a6be5622682f6a5dd3361d185f7/keepass-rs/src/encode.rs
- https://github.com/aivanovski/keepassvault/blob/a65b892defd64a6be5622682f6a5dd3361d185f7/keepass-rs/proto/keepassvault/v1/database.proto
- https://github.com/aivanovski/keepassvault/blob/a65b892defd64a6be5622682f6a5dd3361d185f7/keepass-rs-android/build-native-libraries.sh
- https://github.com/aivanovski/keepassvault/blob/a65b892defd64a6be5622682f6a5dd3361d185f7/keepass-rs-android/build.gradle.kts

**Audit boundary:** source-level spot inspection only. No complete source audit, dependency advisory scan, license-text review, test run, build, Android runtime validation, or interoperability test was performed on the reference project.
