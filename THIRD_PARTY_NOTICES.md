# Third-party notices

## keepass-rs KDBX 4.1 feature regression tests

The adapted integration test `crates/vaultweft-core/tests/kdbx41_upstream_features.rs` is based on the upstream `keepass-rs` v0.18.9 test suite:

https://github.com/sseemayer/keepass-rs/tree/v0.18.9/tests/kdbx41_features.rs

Copyright (c) 2019 Stefan Seemayer

MIT License

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

The upstream `keepass` crate itself is a separate pinned dependency; its license and source metadata are recorded in `Cargo.lock` and the package manifest.


## Vendored keepass-rs 0.18.9

The source in vendor/keepass is based on sseemayer/keepass-rs v0.18.9,
upstream commit 4abbda8b4c2610695b421f5101098000c1fd349f. It is licensed under
MIT; the complete upstream license is retained at vendor/keepass/LICENSE.
Vaultweft replaces the unmaintained chrono date/time dependency with time while
retaining the upstream KDBX parser and writer implementation.


## UniFFI 0.33.0

The Rust-to-Kotlin FFI implementation uses Mozilla UniFFI 0.33.0 and its
associated crates. These crates are licensed under the Mozilla Public License
2.0 (MPL-2.0). The license is explicitly allowed in `deny.toml`; its text is
available at https://www.mozilla.org/MPL/2.0/.
