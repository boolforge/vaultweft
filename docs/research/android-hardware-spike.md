# Android hardware integration spike

**Status:** implementation gate; no Android module or SDK version selected  
**Date:** 2026-12-22

## Decision

Use Yubico's official YubiKit Android SDK as the first hardware integration candidate. Keep Android transport in the platform layer and expose narrow, typed operations to Rust. Do not introduce a Rust USB/PCSC transport into the Android build unless a concrete Android backend is demonstrated.

Official YubiKit documentation describes Android USB and NFC discovery/connection and separate modules for YubiOTP, OATH, PIV, OpenPGP and FIDO2. The Android module exposes ISO/IEC 7816 connections; YubiOTP exposes HMAC-SHA1 challenge-response. This is direct platform evidence, not proof that every module/API/version combination works on Vaultweft's target phone.

## Version pinning gate

Yubico's official release notes now identify **3.4.0 (released 2026-12-09)** as the newest documented release. The official SDK page explicitly says the SDK is versioned as a whole and modules with different version numbers must not be mixed. The 3.4.0 release includes meaningful robustness fixes: CTAPHID channel isolation/cancellation handling, bounded malformed NDEF handling, FIDO input validation, OATH parsing fixes, PIV malformed-data rejection, and explicit documentation that sessions/protocol classes are not thread-safe.

**Do not pin 3.4.0 yet.** The current evidence confirms the upstream release, but the prior Maven Central lookup was stale (it surfaced Android 3.2.0), and this turn has not independently verified that every required artifact (`android`, `yubiotp`, and later `fido`, `oath`, `piv`, `openpgp`) is published at 3.4.0. Before adding Gradle dependencies, verify each exact coordinate and version from Maven Central, record checksums/licenses, and check compatibility with the chosen Android Gradle Plugin, Gradle, JDK and minSdk. If any artifact is missing, choose the newest common published version; never mix module versions.

## Parallel workstreams

These streams can be researched independently, but integration must converge on one versioned Android project:

1. **USB transport:** Android USB Host permission lifecycle, attach/detach, discovery, reconnect, cancellation and device selection. Start read-only.
2. **NFC transport:** Android NFC/IsoDep lifecycle, user-initiated tap, timeout, cancellation, app background/resume and tag loss.
3. **YubiOTP:** inspect YubiKit's YubiOtpSession / HMAC-SHA1 API, challenge size validation, slot behavior, touch-required state, response length and error mapping. No slot configuration in the first spike.
4. **Other applications:** verify FIDO2, OATH, PIV and OpenPGP as distinct modules and protocols. Do not assume one module's transport coverage proves another's feature support.
5. **Rust boundary:** only after the Kotlin SDK calls are understood, define a narrow UniFFI interface for opaque operation requests/results. Kotlin owns OS handles and SDK session objects; Rust owns vault policy and key composition.

## Minimal spike acceptance criteria

- A minimal Android app builds reproducibly from committed Gradle wrapper and version catalog.
- One shared YubiKit version is used for every module in the spike.
- USB and NFC discovery are demonstrated independently on real hardware.
- The app can open and close a read-only session, survive detach/tag-loss, and report cancellation without hanging.
- HMAC-SHA1 challenge-response is tested only with a dedicated non-production YubiKey and a known test challenge; no secrets or APDUs are logged.
- SDK calls are serialized per session unless upstream explicitly documents thread safety.
- No INTERNET permission, analytics, telemetry, or network dependency is introduced.
- Tests cover permission denial, unsupported device, timeout, disconnect, malformed/oversized challenge, touch-required timeout and repeated connect/disconnect.
- Rust/Kotlin calls are tested for repeated invocation, byte-buffer ownership, errors, lifecycle cancellation and background/foreground transitions.

## Security constraints

- Never log challenge bytes, HMAC responses, APDUs, OTP values, PINs, keys or vault contents.
- Do not expose SDK session objects across UniFFI.
- Do not store YubiKey secrets in Android preferences or ordinary files.
- Do not configure, overwrite or delete YubiKey slots in the normal unlock path.
- Treat NFC/USB disconnects and timeouts as failure, never as successful authentication.
- Validate the selected KDBX protocol's exact challenge length before calling YubiKit.
- Keep hardware operations outside concurrent KDBX file operations; serialize each physical session.

## Evidence

- Yubico YubiKit Android overview: https://developers.yubico.com/yubikit-android/
- YubiKit Android module: https://developers.yubico.com/yubikit-android/android/
- YubiKit Android YubiOTP module: https://developers.yubico.com/yubikit-android/yubiotp/
- YubiKit Android release notes: https://developers.yubico.com/yubikit-android/Release_Notes.html
- Maven Central Android artifact: https://central.sonatype.com/artifact/com.yubico.yubikit/android
- Yubico Android getting started: https://developers.yubico.com/Mobile/Android/index.html

**Not yet proven:** no Gradle build, emulator run, NFC test, USB test, real YubiKey operation, UniFFI call, or Android device compatibility test has been executed by this repository.
