#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
: "${ANDROID_HOME:?ANDROID_HOME must point to the Android SDK}"
if [[ -z "${ANDROID_NDK_HOME:-}" ]]; then
  if [[ -n "${ANDROID_NDK_ROOT:-}" ]]; then
    export ANDROID_NDK_HOME="$ANDROID_NDK_ROOT"
  elif [[ -d "$ANDROID_HOME/ndk" ]]; then
    NDK_VERSION="$(find "$ANDROID_HOME/ndk" -mindepth 1 -maxdepth 1 -type d -printf '%f\n' | sort -V | tail -n 1)"
    [[ -n "$NDK_VERSION" ]] || { echo "No Android NDK found under $ANDROID_HOME/ndk" >&2; exit 1; }
    export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/$NDK_VERSION"
  else
    echo "Install an Android NDK and set ANDROID_NDK_HOME." >&2
    exit 1
  fi
fi
if ! command -v cargo >/dev/null 2>&1 || ! command -v rustup >/dev/null 2>&1; then
  echo "Rust stable (cargo and rustup) is required; install it before running this task." >&2
  exit 1
fi
if ! command -v cargo-ndk >/dev/null 2>&1 || ! cargo ndk --version 2>&1 | grep -q '4.1.2'; then
  cargo install cargo-ndk --version 4.1.2 --locked --force
fi
if ! command -v uniffi-bindgen >/dev/null 2>&1 || ! uniffi-bindgen --version 2>&1 | grep -q '0.33.0'; then
  cargo install uniffi --version 0.33.0 --features cli --locked --force
fi
rustup target add aarch64-linux-android x86_64-linux-android
BINDINGS_DIR="$ROOT/app/build/generated/source/uniffi"
JNI_LIBS_DIR="$ROOT/app/build/generated/jniLibs"
mkdir -p "$BINDINGS_DIR" "$JNI_LIBS_DIR"
# Bindgen executes on the host, so generate from the host cdylib, not an Android ELF.
cargo build --release -p vaultweft-core --locked
uniffi-bindgen generate \
  --library "$ROOT/target/release/libvaultweft_core.so" \
  --language kotlin \
  --out-dir "$BINDINGS_DIR" \
  --config "$ROOT/crates/vaultweft-core/uniffi.toml"
cargo ndk -t arm64-v8a -t x86_64 --platform 26 -o "$JNI_LIBS_DIR" \
  build --release -p vaultweft-core --locked
