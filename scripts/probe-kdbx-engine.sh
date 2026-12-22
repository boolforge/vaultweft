#!/usr/bin/env bash
# Isolated, non-production build probe for upstream KeePass engine releases.
set -euo pipefail

rustup target add aarch64-linux-android
probe_root="$(mktemp -d)"
trap 'rm -rf "$probe_root"' EXIT

for version in 0.13.20 0.18.9; do
  probe_dir="$probe_root/keepass-$version"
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
  echo "=== keepass $version: generate isolated lockfile ==="
  cargo generate-lockfile --manifest-path "$probe_dir/Cargo.toml"
  echo "=== keepass $version: host API smoke tests ==="
  cargo test --manifest-path "$probe_dir/Cargo.toml" --locked
  echo "=== keepass $version: Android ARM64 dependency check ==="
  cargo check --manifest-path "$probe_dir/Cargo.toml" --locked --target aarch64-linux-android
done
