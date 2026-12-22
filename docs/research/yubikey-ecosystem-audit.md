# YubiKey and hardware-key ecosystem audit

**Status:** reconnaissance inventory; no dependency approved  
**Date:** 2026-12-22

## Integration policy

Vaultweft should reuse maintained protocol implementations where they fit the Android/Rust architecture, but must not import entire CLI applications, desktop daemons, VPNs, PAM modules, SSH agents, or cloud services into the mobile vault. Each candidate must pass source provenance, license, MSRV, dependency, unsafe-code, security-advisory, test and Android/aarch64 compatibility checks. Keep hardware access behind typed interfaces and keep secrets/APDUs out of logs.

## Highest-priority candidates

| Project | Evidence observed | Potential use | Initial disposition |
|---|---|---|---|
| [Yubico/yubikey-manager](https://github.com/Yubico/yubikey-manager) | Official Yubico Rust workspace with yubikit, ykman, CLI and service crates; Apache-2.0; Rust 1.89. | Strong source for protocol behavior and possibly reusable Rust modules. | Inspect library crates, not CLI/service wholesale. MSRV matches Vaultweft's current 1.89 floor; verify Android support and platform gating. |
| [iqlusioninc/yubikey.rs](https://github.com/iqlusioninc/yubikey.rs) | Rust PIV driver using PC/SC; PIV RSA/ECC. Manifest 0.9.0-rc.0, Rust 1.89, BSD-2-Clause. README explicitly warns no security audit and experimental status. | PIV operations and protocol reference on desktop/PCSC. | Not Android USB/NFC transport. The explicit no-audit warning and experimental status block production adoption without substantial review. |
| [str4d/age-plugin-yubikey](https://github.com/str4d/age-plugin-yubikey) | Age plugin using PIV-backed identities; 0.6.0, Rust 1.89, MIT OR Apache-2.0; PC/SC requirements. | PIV-backed encryption and age plugin protocol reference. | Reference/tool, not vault engine. Not KeePassXC HMAC challenge-response. |
| [str4d/rage](https://github.com/str4d/rage) | Rust age CLI and library. | Optional backup/export envelope. | Not KDBX substitute; only evaluate if age export is explicitly required. |
| [Yubico/yubico-pkcs11](https://github.com/Yubico/yubico-pkcs11) | Yubico PKCS#11 implementation for YubiHSM and YubiKey PIV. | PIV/PKCS#11 compatibility reference. | Not direct Android dependency absent a supported Android PKCS#11 path. |
| [louib/challenge-response](https://github.com/louib/challenge-response) | Pure Rust HMAC-SHA1 and OTP challenge support advertised for YubiKey, OnlyKey and Nitrokey. No recognized SPDX license surfaced in repository metadata. | Low-level challenge-response candidate/reference. | License/provenance blocker. Verify protocol semantics, slot behavior, transport and test vectors. |
| [Esl1h/ykoxide](https://github.com/Esl1h/ykoxide) | Rust toolkit description covers age, PIV, FIDO2, challenge-response, encryption and SSH signing. | Consolidated protocol reference. | Experimental candidate; audit source, license, MSRV, transport and module maturity. |
| [spmadden/irox-yubikey](https://github.com/spmadden/irox-yubikey) | Described as a native Rust YubiKey library. | Potential low-level implementation. | Unverified applet/transport and security posture. |
| [qpernil/pkcs11rs](https://github.com/qpernil/pkcs11rs) | Rust PKCS#11 module for YubiKey/YubiHSM. | PKCS#11 reference. | Check native ABI, PC/SC and applet coverage; not automatically Android-suitable. |
| [nodelibdev/hardware-keys](https://github.com/nodelibdev/hardware-keys) | Native bindings for YubiKey PIV, Apple Secure Enclave and Windows TPM. | Hardware abstraction reference. | Verify actual backend support; not evidence of Android NFC/USB support. |
| [wiktor-k/age-plugin-openpgp-card](https://github.com/wiktor-k/age-plugin-openpgp-card) | Age plugin for Ed25519 OpenPGP Card devices. | OpenPGP Card interoperability reference. | Separate applet/key model; not PIV or HMAC challenge-response. |
| [PentHertz/LUKSbox](https://github.com/PentHertz/LUKSbox) | Rust encrypted-container app with FIDO2, TPM and hybrid PQ key slots. | Threat-model and hardware-factor reference. | Application, not drop-in library. Do not import its container/PQ scheme without a separate design. |
| [bramsoffchains/99p](https://github.com/bramsoffchains/99p) | Rust password manager described as living on a YubiKey. | Product and UX reference. | Inspect ideas/tests; no library boundary or KDBX compatibility established. |
| [DefGuard/defguard](https://github.com/DefGuard/defguard) | Zero-trust access management / WireGuard MFA. | Authentication architecture reference. | Out of scope for offline vault runtime. |
| [vouch-sh/vouch](https://github.com/vouch-sh/vouch) | Hardware-backed developer credentials. | Signing/policy reference. | Out of scope as runtime dependency unless developer signing becomes a feature. |

## Remaining user-supplied repositories

### PIV, signing, certificates and agents

- [Yubico/yubihsm-manager](https://github.com/Yubico/yubihsm-manager) — Rust YubiHSM CLI; Apache-2.0; HSM management, not ordinary YubiKey OTP.
- [Yubico/yubihsm-setup](https://github.com/Yubico/yubihsm-setup) — YubiHSM setup tooling; separate product scope.
- [obelisk/rustica](https://github.com/obelisk/rustica) — SSH certificate authority using YubiKey.
- [SvarogLab/yubica](https://github.com/SvarogLab/yubica) — offline root CA using PIV.
- [carl-wallace/certval-yubikey](https://github.com/carl-wallace/certval-yubikey) — PIV credentials for CMS signing/decryption.
- [dgehri/yubikey-signer](https://github.com/dgehri/yubikey-signer) — YubiKey signing tool.
- [IniterWorker/yubikey-agent-rs](https://github.com/IniterWorker/yubikey-agent-rs) — Rust YubiKey agent.
- [notabug8/vt-yubi](https://github.com/notabug8/vt-yubi) — PIV-backed KMS/SSH agent.
- [carl-wallace/pbyk](https://github.com/carl-wallace/pbyk) — YubiKey enrollment and virtual smart-card tooling.
- [Yengas/openpgp-did](https://github.com/Yengas/openpgp-did) — OpenPGP smart-card DID/SSI.
- [kleberbaum/age-plugin-piv25519](https://github.com/kleberbaum/age-plugin-piv25519) — age/PIV Ed25519 experiment; cryptographic construction needs independent review.
- [Aivyx-Agent/aivyx-yubi](https://github.com/Aivyx-Agent/aivyx-yubi) — archived OpenPGP-card signing project.
- [MystenLabs/yubigen](https://github.com/MystenLabs/yubigen) — Sui address/signing tool.
- [stars-labs/yubiwallet](https://github.com/stars-labs/yubiwallet) — blockchain hardware wallet; outside password-vault scope.
- [postcryptum-research/agent-keys](https://github.com/postcryptum-research/agent-keys) — hardware-held keys and AI-agent spending controls; not needed in offline vault runtime.
- [postcryptum-research/tee-signer](https://github.com/postcryptum-research/tee-signer) — SGX/Bitcoin signer; outside scope.
- [greenlima/sealed-review](https://github.com/greenlima/sealed-review) — TEE attestation and YubiKey countersigning; outside core vault scope.
- [jemilsson/syna](https://github.com/jemilsson/syna) — hardware-attestation verifier; possible future attestation reference.
- [adrianchifor/shomei](https://github.com/adrianchifor/shomei) — hardware-attested YubiKey auth proxy; server-side.
- [Keynoxis/keynoxis](https://github.com/Keynoxis/keynoxis) — SSH agent using Secure Enclave/FIDO2; desktop-focused.
- [blturan/keymate](https://github.com/blturan/keymate) — macOS security-key management.
- [Mayorsk1/yubirelay-host](https://github.com/Mayorsk1/yubirelay-host) — Windows WebAuthn relay host.
- [DimMarr/yubikey-touch-detector](https://github.com/DimMarr/yubikey-touch-detector) — touch notification utility; OS integration reference only.

### Password managers, derivation and encrypted storage

- [mashariqk/coyote](https://github.com/mashariqk/coyote) — early Rust post-quantum password manager; cryptographic claims unverified.
- [lyzstrik/zkeep](https://github.com/lyzstrik/zkeep) — broad vault/backup orchestrator; inspect scope and dependencies.
- [zxczxcas1/xFloat](https://github.com/zxczxcas1/xFloat) — hardware-key password manager with agent access; experimental.
- [gpxl-dev/yubivault](https://github.com/gpxl-dev/yubivault) — YubiKey file encryption; experimental.
- [TheHolyOneZ/ZPassword-Desktop](https://github.com/TheHolyOneZ/ZPassword-Desktop) — desktop password vault; possible UX/import reference, not Android engine evidence.
- [Jarusk/pass-rs](https://github.com/Jarusk/pass-rs) — static password generator, not a KeePass database engine.
- [kigster/sopsy](https://github.com/kigster/sopsy) — team secrets tool based on SOPS/age; online/team workflow outside offline core.
- [douzebis/yb](https://github.com/douzebis/yb) — YubiKey-backed object store; possible storage design reference.
- [grag0ry/hmacseal](https://github.com/grag0ry/hmacseal) — FIDO2 hmac-secret sealed data; separate protocol and key-derivation semantics.
- [ICreateThunder/ykdf](https://github.com/ICreateThunder/ykdf) — YubiKey key derivation framework; protocol/license audit required.
- [jurStv/yubisha](https://github.com/jurStv/yubisha) — FIDO2 hmac-secret derivation CLI; not KeePassXC HMAC-SHA1.
- [rickycodes/gpui-pass](https://github.com/rickycodes/gpui-pass) — desktop pass frontend; not KDBX/Android engine.

### USB, virtual devices and transport

- [qpernil/virtual-yubikey](https://github.com/qpernil/virtual-yubikey) — virtual FIDO2/PIV test device; test infrastructure only.
- [revesis/usbwire](https://github.com/revesis/usbwire) — USB-over-network bridge; exclude from Vaultweft runtime.
- [medking82/PortRipple](https://github.com/medking82/PortRipple) — USB-over-LAN/SSH; exclude from offline vault runtime.
- [summershrimp/vusbipd-ccid](https://github.com/summershrimp/vusbipd-ccid) — virtual CCID reader; test-lab reference only.
- [skirsdeda/yubikey-toucher](https://github.com/skirsdeda/yubikey-toucher) — touch simulator; test-only, never authentication substitute.
- [Matek85/fido2-cred-manager](https://github.com/Matek85/fido2-cred-manager) — CTAP2 credential manager CLI; protocol reference only.
- [fishman7337/yubikey-secure-endpoint-system](https://github.com/fishman7337/yubikey-secure-endpoint-system) — endpoint watchdog/dashboard; not a library.
- [Shaneosaure/GhostWire](https://github.com/Shaneosaure/GhostWire) — Windows WireGuard client; outside Android/offline vault scope.

### Other supplied tools

- [z4yx/pam_rssh](https://github.com/z4yx/pam_rssh) — remote sudo via ssh-agent; Linux PAM, out of scope.
- [Yubico/GlobalProtect-openconnect](https://github.com/Yubico/GlobalProtect-openconnect) — supplied URL did not resolve to a verified repository during this pass; identity not inferred.
- [Yubico/yubikey-manager](https://github.com/Yubico/yubikey-manager) — see priority list.
- [str4d/rage](https://github.com/str4d/rage) — see priority list.
- [vouch-sh/vouch](https://github.com/vouch-sh/vouch) — see priority list.

## Protocol separation: critical

| Capability | Meaning | Vaultweft boundary |
|---|---|---|
| KeePassXC YubiKey challenge-response | HMAC-SHA1 response used in KeePass composite-key derivation, with KeePass-specific challenge and database key composition. | Unlock adapter; validate exact protocol and fixtures. |
| FIDO2 CTAP2 hmac-secret | Authenticator extension deriving a secret for a relying-party credential. | Separate feature; not interchangeable with HMAC-SHA1. |
| PIV | Smart-card applet for certificates and asymmetric key operations. | Separate module; Android ISO-DEP/USB APDU integration needed. |
| OpenPGP Card | Smart-card applet for OpenPGP keys and operations. | Separate module; not PIV. |
| OATH | TOTP/HOTP credential applet. | Separate OTP feature; not vault unlock. |
| PKCS#11 | Standard cryptographic token API. | Host integration layer; not transport protocol. |
| age plugin | External plugin protocol for file-encryption identities. | Optional backup/export interoperability, not KDBX. |

## Staged implementation proposal

1. **Stage 0 — provenance and license:** pin exact repositories, release tags/commits, package names, licenses and checksums. Resolve keepass-rs provenance separately.
2. **Stage 1 — KDBX read-only:** choose one audited KDBX crate and expose a narrow Rust facade; verify KeePassXC/KeePassDX fixtures.
3. **Stage 2 — Android YubiKey transport:** official YubiKit USB/NFC first; no PC/SC-only dependency in the Android path.
4. **Stage 3 — KeePassXC challenge-response:** connect proven HMAC/transport primitives; test protocol vectors and real-device interoperability. Never reuse FIDO2 hmac-secret by analogy.
5. **Stage 4 — safe writes and merge:** upstream writer, atomic SAF persistence, interrupted-write recovery and conflict semantics.
6. **Stage 5 — PIV/OpenPGP/OATH/FIDO2:** separate capabilities, each with its own acceptance tests and threat-model update.
7. **Stage 6 — optional age backup/export:** only if desired; separate from the KDBX source of truth.

## Hard exclusions

- No remote USB-over-IP/relay services in the vault runtime.
- No network permission, cloud account, telemetry or background network dependency.
- No experimental post-quantum construction adopted solely because a repository advertises it.
- No production authentication based on simulated YubiKey/touch devices.
- No PIV, OpenPGP, FIDO2 or OATH API treated as a drop-in implementation of KeePassXC HMAC-SHA1.
- No copying whole applications into Vaultweft. Prefer crates, narrow APIs and upstream maintenance.

## Evidence and limitations

GitHub repository metadata was queried on 2026-12-22 for the deduplicated user-supplied list. Source-level inspection covered iqlusioninc/yubikey.rs README and manifest (PC/SC PIV scope, explicit no-audit warning, Rust 1.89, BSD-2-Clause); str4d/age-plugin-yubikey README and manifest (age plugin, PC/SC, Rust 1.89, MIT OR Apache-2.0, exact yubikey 0.9.0-rc.0); and Yubico/yubikey-manager workspace manifest (Rust 1.89, Apache-2.0, Rust workspace crates and hardware dependencies).

For all other repositories, descriptions and metadata are discovery clues only. No full code audit, build, fuzzing, test execution, license-text verification, Android build, hardware test or dependency selection is claimed. Stars, activity dates and descriptions are not security signals. Before dependency adoption, inspect tagged source and package manifests directly.