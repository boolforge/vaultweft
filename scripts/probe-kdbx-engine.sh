#!/usr/bin/env bash
# Isolated, non-production build probe for upstream KeePass engine releases.
set -euo pipefail

rustup toolchain install 1.89.0 --profile minimal
rustup target add --toolchain 1.89.0 aarch64-linux-android
rustup target add --toolchain stable aarch64-linux-android

probe_root="$(mktemp -d)"
trap 'rm -rf "$probe_root"' EXIT

run_probe() {
  local version="$1"
  local toolchain="$2"
  local probe_dir="$probe_root/keepass-$version"
  mkdir -p "$probe_dir/src"

  cat > "$probe_dir/Cargo.toml" <<EOF
[package]
name = "vaultweft-keepass-probe"
version = "0.1.0"
edition = "2021"
publish = false

[dependencies]
keepass = { version = "=$version", default-features = false }
EOF
  cat > "$probe_dir/src/lib.rs" <<'EOF'
use keepass::{Database, DatabaseKey};

pub fn rejects_empty_database() -> bool {
    Database::parse(&[], DatabaseKey::new()).is_err()
}

#[cfg(test)]
mod tests {
    #[test]
    fn empty_input_is_rejected_without_panicking() {
        assert!(super::rejects_empty_database());
    }

    #[test]
    fn short_header_is_rejected_without_panicking() {
        assert!(keepass::Database::parse(
            &[0_u8; 12],
            keepass::DatabaseKey::new()
        ).is_err());
    }
}
EOF

  echo "=== keepass $version using Rust $toolchain: generate isolated lockfile ==="
  rustup run "$toolchain" cargo generate-lockfile --manifest-path "$probe_dir/Cargo.toml"
  echo "=== keepass $version: host API smoke tests ==="
  rustup run "$toolchain" cargo test --manifest-path "$probe_dir/Cargo.toml" --locked
  echo "=== keepass $version: Android ARM64 dependency check ==="
  rustup run "$toolchain" cargo check --manifest-path "$probe_dir/Cargo.toml" --locked --target aarch64-linux-android
}

run_probe 0.13.20 1.89.0
run_probe 0.18.9 1.89.0
run_probe 0.18.9 stable

run_crypto_probe() {
  local argon_version="$1"
  local toolchain="$2"
  local probe_dir="$probe_root/crypto-$argon_version"
  mkdir -p "$probe_dir/src"

  cat > "$probe_dir/Cargo.toml" <<EOF
[package]
name = "vaultweft-crypto-probe"
version = "0.1.0"
edition = "2021"
publish = false

[dependencies]
argon2 = { version = "=$argon_version", default-features = false, features = ["alloc"] }
chacha20poly1305 = { version = "=0.11.0", default-features = false, features = ["alloc"] }
aes-gcm = { version = "=0.11.1", default-features = false, features = ["alloc"] }
EOF
  printf "%s\n" "// Compile-only compatibility probe; no production API or parameters are selected." > "$probe_dir/src/lib.rs"

  echo "=== RustCrypto Argon2 $argon_version with Rust $toolchain: generate isolated lockfile ==="
  rustup run "$toolchain" cargo generate-lockfile --manifest-path "$probe_dir/Cargo.toml"
  echo "=== RustCrypto Argon2 $argon_version + AEAD crates: host check ==="
  rustup run "$toolchain" cargo check --manifest-path "$probe_dir/Cargo.toml" --locked
  echo "=== RustCrypto Argon2 $argon_version + AEAD crates: Android ARM64 check ==="
  rustup run "$toolchain" cargo check --manifest-path "$probe_dir/Cargo.toml" --locked --target aarch64-linux-android
}

# The 0.5.3 release line has published metadata declaring MSRV 1.65;
# the current 0.6.0 upstream line declares Rust 1.87.
run_crypto_probe 0.6.0 1.89.0
run_crypto_probe 0.6.0 stable
