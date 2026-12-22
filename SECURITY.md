# Security policy

Vaultweft is currently an early bootstrap repository and is not suitable for storing real credentials or private keys.

## Reporting a vulnerability

Please do not publish exploitable details in a public issue. Use GitHub's private vulnerability reporting for this repository if enabled. If it is unavailable, contact the maintainers privately through a verified channel before disclosing details publicly.

## Scope

Security reviews should include Rust core code, Android platform integration, FFI boundaries, dependency supply chain, KDBX compatibility, YubiKey protocol handling, and storage/concurrency behavior.

## Current limitations

No production vault, cryptographic, YubiKey, or Android credential functionality is implemented. Passing the initial Rust CI does not imply that the application is secure or ready for use.
