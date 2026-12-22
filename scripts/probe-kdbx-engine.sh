#!/usr/bin/env bash
# Isolated, non-production build probe for upstream KeePass engine releases.
set -euo pipefail

rustup toolchain install 1.85.1 --profile minimal
rustup target add --toolchain 1.85.1 aarch64-linux-android
rustup target add aarch64-linux-android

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

run_probe 0.13.20 1.85.1
run_probe 0.18.9 stable
