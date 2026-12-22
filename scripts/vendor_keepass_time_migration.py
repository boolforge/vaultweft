#!/usr/bin/env python3
"""Vendor the pinned keepass-rs source and replace its unmaintained chrono dependency."""
from __future__ import annotations

import shutil
import re
import subprocess
import sys
from pathlib import Path

PINNED_UPSTREAM_COMMIT = "4abbda8b4c2610695b421f5101098000c1fd349f"
ROOT = Path(__file__).resolve().parents[1]
UPSTREAM = Path(sys.argv[1]).resolve()
VENDOR = ROOT / "vendor" / "keepass"


def replace_once(text: str, old: str, new: str, label: str) -> str:
    if old not in text:
        raise SystemExit(f"expected upstream {label} block was not found")
    return text.replace(old, new, 1)


actual_commit = subprocess.check_output(
    ["git", "-C", str(UPSTREAM), "rev-parse", "HEAD"], text=True
).strip()
if actual_commit != PINNED_UPSTREAM_COMMIT:
    raise SystemExit(f"unexpected keepass-rs source commit: {actual_commit}")

if VENDOR.exists():
    shutil.rmtree(VENDOR)
VENDOR.mkdir(parents=True)
shutil.copytree(UPSTREAM / "src", VENDOR / "src")
if (UPSTREAM / "examples").is_dir():
    shutil.copytree(UPSTREAM / "examples", VENDOR / "examples")
for name in ("Cargo.toml", "README.md", "LICENSE"):
    shutil.copy2(UPSTREAM / name, VENDOR / name)

manifest_path = VENDOR / "Cargo.toml"
manifest = manifest_path.read_text()
manifest = replace_once(manifest, 'version = "0.0.0-placeholder-version"', 'version = "0.18.9"', "package version")
manifest = replace_once(manifest, 'serialization = ["serde_json", "chrono/serde"]', 'serialization = ["serde_json", "time/serde"]', "serialization feature")
chrono_block = '''chrono = { version = "0.4.23", default-features = false, features = [
    "serde",
    "clock",
    "std",
] }
'''
manifest = replace_once(manifest, chrono_block, "", "chrono dependency")
manifest = replace_once(
    manifest,
    'quick-xml = { version = "0.42", features = ["serialize", "overlapped-lists"] }',
    'quick-xml = { version = "0.42", features = ["serialize", "overlapped-lists"] }\n'
    'time = { version = "=0.3.55", default-features = false, features = ["std", "formatting", "parsing", "macros", "serde"] }',
    "time dependency insertion",
)
manifest_path.write_text(manifest)

timestamp = r'''use base64::{engine::general_purpose as base64_engine, Engine as _};
use serde::{Deserialize, Serialize, Serializer};
use time::{Duration, PrimitiveDateTime, format_description, macros::datetime};

const ISO8601_FORMAT: &str = "[year]-[month]-[day]T[hour]:[minute]:[second]Z";

/// In KDBX4, timestamps are seconds since 0001-01-01 00:00:00, Base64 encoded.
pub fn get_epoch_baseline() -> PrimitiveDateTime {
    datetime!(0001-01-01 00:00)
}

#[derive(Debug, Clone, Copy)]
pub enum TimestampMode {
    Base64,
    Iso8601,
}

#[derive(Debug)]
pub struct Timestamp {
    pub mode: TimestampMode,
    pub time: PrimitiveDateTime,
}

impl Timestamp {
    pub fn new_base64(time: PrimitiveDateTime) -> Self {
        Timestamp { mode: TimestampMode::Base64, time }
    }

    pub fn new_iso8601(time: PrimitiveDateTime) -> Self {
        Timestamp { mode: TimestampMode::Iso8601, time }
    }
}

impl Default for Timestamp {
    fn default() -> Self {
        Timestamp::new_base64(datetime!(1970-01-01 00:00))
    }
}

impl From<Timestamp> for PrimitiveDateTime {
    fn from(timestamp: Timestamp) -> Self {
        timestamp.time
    }
}

impl From<PrimitiveDateTime> for Timestamp {
    fn from(timestamp: PrimitiveDateTime) -> Self {
        Timestamp::new_base64(timestamp)
    }
}

impl<'de> Deserialize<'de> for Timestamp {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        if value.is_empty() {
            return Ok(Timestamp::new_base64(get_epoch_baseline()));
        }

        let format = format_description::parse(ISO8601_FORMAT)
            .map_err(serde::de::Error::custom)?;
        match PrimitiveDateTime::parse(&value, &format) {
            Ok(timestamp) => Ok(Timestamp::new_iso8601(timestamp)),
            Err(_) => {
                let decoded = base64_engine::STANDARD
                    .decode(value)
                    .map_err(serde::de::Error::custom)?;
                let mut bytes = [0_u8; 8];
                if decoded.len() < bytes.len() {
                    return Err(serde::de::Error::custom(
                        "timestamp: the base64 value is shorter than 8 bytes",
                    ));
                }
                #[allow(clippy::indexing_slicing)]
                bytes.copy_from_slice(&decoded[0..8]);
                let timestamp =
                    get_epoch_baseline() + Duration::seconds(i64::from_le_bytes(bytes));
                Ok(Timestamp::new_base64(timestamp))
            }
        }
    }
}

impl Serialize for Timestamp {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self.mode {
            TimestampMode::Iso8601 => {
                let format = format_description::parse(ISO8601_FORMAT)
                    .map_err(serde::ser::Error::custom)?;
                let value = self.time.format(&format).map_err(serde::ser::Error::custom)?;
                serializer.serialize_str(&value)
            }
            TimestampMode::Base64 => {
                let seconds = (self.time - get_epoch_baseline()).whole_seconds();
                let encoded = base64_engine::STANDARD.encode(seconds.to_le_bytes());
                serializer.serialize_str(&encoded)
            }
        }
    }
}

#[allow(clippy::unwrap_used)]
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Serialize, Deserialize)]
    struct Test<T>(T);

    fn parse_datetime(value: &str) -> PrimitiveDateTime {
        let format = format_description::parse(
            "[year]-[month]-[day]T[hour]:[minute]:[second]",
        )
        .unwrap();
        PrimitiveDateTime::parse(value, &format).unwrap()
    }

    #[test]
    fn test_deserialize_timestamp_iso8601() {
        let value = "2023-10-05T12:34:56Z";
        let timestamp: Timestamp = quick_xml::de::from_str(value).unwrap();
        assert_eq!(timestamp.time, parse_datetime("2023-10-05T12:34:56"));
        assert!(matches!(timestamp.mode, TimestampMode::Iso8601));
    }

    #[test]
    fn test_deserialize_timestamp_base64() {
        let value = "AQAAAAAAAAA=";
        let timestamp: Timestamp = quick_xml::de::from_str(value).unwrap();
        assert_eq!(timestamp.time, get_epoch_baseline() + Duration::seconds(1));
        assert!(matches!(timestamp.mode, TimestampMode::Base64));
    }

    #[test]
    fn test_deserialize_empty_timestamp_is_the_baseline() {
        use serde::de::value::{Error, StrDeserializer};
        use serde::de::IntoDeserializer;
        let deserializer: StrDeserializer<'_, Error> = "".into_deserializer();
        let timestamp = Timestamp::deserialize(deserializer).unwrap();
        assert_eq!(timestamp.time, get_epoch_baseline());
        assert!(matches!(timestamp.mode, TimestampMode::Base64));
    }

    #[test]
    fn test_deserialize_short_base64_timestamp_is_an_error() {
        use serde::de::value::{Error, StrDeserializer};
        use serde::de::IntoDeserializer;
        let deserializer: StrDeserializer<'_, Error> = "AQAAAA==".into_deserializer();
        assert!(Timestamp::deserialize(deserializer).is_err());
    }

    #[test]
    fn test_serialize_timestamp_iso8601() {
        let timestamp = Timestamp {
            mode: TimestampMode::Iso8601,
            time: parse_datetime("2023-10-05T12:34:56"),
        };
        let serialized = quick_xml::se::to_string(&Test(timestamp)).unwrap();
        assert_eq!(serialized, "<Test>2023-10-05T12:34:56Z</Test>");
    }

    #[test]
    fn test_serialize_timestamp_base64() {
        let timestamp = Timestamp {
            mode: TimestampMode::Base64,
            time: get_epoch_baseline() + Duration::seconds(1),
        };
        let serialized = quick_xml::se::to_string(&Test(timestamp)).unwrap();
        assert_eq!(serialized, "<Test>AQAAAAAAAAA=</Test>");
    }
}
'''
(VENDOR / "src/format/xml_db/timestamp.rs").write_text(timestamp)

times = r'''use time::{OffsetDateTime, PrimitiveDateTime, Time, macros::datetime};

/// Timestamps for a Group or Entry.
///
/// KeePass stores no timezone information or sub-second precision, so times
/// are represented as second-precision UTC-naive values.
#[derive(Debug, PartialEq, Eq, Clone)]
#[non_exhaustive]
#[cfg_attr(feature = "serialization", derive(serde::Serialize))]
pub struct Times {
    /// The time of creation.
    pub creation: Option<PrimitiveDateTime>,
    /// The time of the last modification.
    pub last_modification: Option<PrimitiveDateTime>,
    /// The time of the last access.
    pub last_access: Option<PrimitiveDateTime>,
    /// The time of expiration.
    pub expiry: PrimitiveDateTime,
    /// The time of the last location change.
    pub location_changed: Option<PrimitiveDateTime>,
    /// Whether the entry or group expires.
    pub expires: Option<bool>,
    /// The number of times the entry or group has been accessed.
    pub usage_count: Option<usize>,
}

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
fn now_timestamp() -> i64 {
    OffsetDateTime::now_utc().unix_timestamp()
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn now_timestamp() -> i64 {
    let milliseconds = js_sys::Date::now();
    (milliseconds / 1000.0) as i64
}

impl Default for Times {
    fn default() -> Self {
        Self {
            creation: None,
            last_modification: None,
            last_access: None,
            expiry: datetime!(1970-01-01 00:00),
            location_changed: None,
            expires: None,
            usage_count: None,
        }
    }
}

impl Times {
    /// Returns the current time at whole-second precision.
    #[allow(clippy::expect_used, clippy::missing_panics_doc)]
    pub fn now() -> PrimitiveDateTime {
        let now = OffsetDateTime::from_unix_timestamp(now_timestamp())
            .expect("current system time is in the supported date range");
        let time = Time::from_hms(now.hour(), now.minute(), now.second())
            .expect("system clock returned a valid time");
        PrimitiveDateTime::new(now.date(), time)
    }

    /// Returns 1970-01-01 00:00:00 UTC.
    pub fn epoch() -> PrimitiveDateTime {
        datetime!(1970-01-01 00:00)
    }

    /// Creates a new Times instance with current timestamps and default counters.
    pub fn new() -> Self {
        let now = Times::now();
        Times {
            creation: Some(now),
            last_modification: Some(now),
            last_access: Some(now),
            expiry: now,
            location_changed: Some(now),
            expires: Some(false),
            usage_count: Some(0),
        }
    }
}
'''
(VENDOR / "src/db/types/times.rs").write_text(times)

merge_path = VENDOR / "src/db/merge.rs"
merge = merge_path.read_text()
merge = merge.replace("use chrono::NaiveDateTime;", "use time::PrimitiveDateTime;")
merge = merge.replace("Option<&chrono::NaiveDateTime>", "Option<&PrimitiveDateTime>")
merge = merge.replace(
    "fn at(secs: i64) -> chrono::NaiveDateTime {\n        chrono::DateTime::from_timestamp(secs, 0).unwrap().naive_utc()\n    }",
    "fn at(secs: i64) -> PrimitiveDateTime {\n        Times::epoch() + time::Duration::seconds(secs)\n    }",
)
merge = merge.replace(
    "Option<chrono::NaiveDateTime>",
    "Option<PrimitiveDateTime>",
)
merge = merge.replace(
    "fn later(secs: i64) -> chrono::NaiveDateTime {\n        Times::now() + chrono::TimeDelta::seconds(secs)\n    }",
    "fn later(secs: i64) -> PrimitiveDateTime {\n        Times::now() + time::Duration::seconds(secs)\n    }",
)
merge_path.write_text(merge)

icon_path = VENDOR / "src/db/types/icon.rs"
icon = icon_path.read_text()
icon = icon.replace("use chrono::NaiveDateTime;", "use time::PrimitiveDateTime;")
icon = icon.replace("Option<NaiveDateTime>", "Option<PrimitiveDateTime>")
icon_path.write_text(icon)

custom_data_path = VENDOR / "src/db/types/custom_data.rs"
custom_data = custom_data_path.read_text()
custom_data = custom_data.replace("use chrono::NaiveDateTime;", "use time::PrimitiveDateTime;")
custom_data = custom_data.replace("Option<NaiveDateTime>", "Option<PrimitiveDateTime>")
custom_data_path.write_text(custom_data)

meta_path = VENDOR / "src/db/types/meta.rs"
meta = meta_path.read_text()
meta = meta.replace("use chrono::NaiveDateTime;", "use time::PrimitiveDateTime;")
meta = meta.replace("Option<NaiveDateTime>", "Option<PrimitiveDateTime>")
meta_path.write_text(meta)

types_mod_path = VENDOR / "src/db/types/mod.rs"
types_mod = types_mod_path.read_text()
types_mod = types_mod.replace("use chrono::NaiveDateTime;", "use time::PrimitiveDateTime;")
types_mod = types_mod.replace("Option<NaiveDateTime>", "Option<PrimitiveDateTime>")
types_mod_path.write_text(types_mod)

def patch_xml_test(path: Path, pattern: str, replacement: str, import_old: str | None = None, import_new: str | None = None) -> None:
    source = path.read_text()
    if import_old and import_new:
        source = source.replace(import_old, import_new)
    source, count = re.subn(pattern, replacement, source)
    if count == 0:
        raise SystemExit(f"no timestamp test patterns found in {path.relative_to(ROOT)}")
    if "fn parse_datetime(" not in source:
        source = source.replace(
            "    use super::*;",
            """    use super::*;

    fn parse_datetime(value: &str) -> time::PrimitiveDateTime {
        let format = time::format_description::parse(
            "[year]-[month]-[day]T[hour]:[minute]:[second]",
        )
        .unwrap();
        time::PrimitiveDateTime::parse(value, &format).unwrap()
    }""",
            1,
        )
    path.write_text(source)

patch_xml_test(
    VENDOR / "src/format/xml_db/times.rs",
    r'chrono::NaiveDateTime::parse_from_str\("([^"]+)", "%Y-%m-%dT%H:%M:%S"\)\.unwrap\(\)',
    r'parse_datetime("\1")',
)
patch_xml_test(
    VENDOR / "src/format/xml_db/meta.rs",
    r'NaiveDateTime::from_str\("([^"]+)"\)\.unwrap\(\)',
    r'parse_datetime("\1")',
    "use chrono::NaiveDateTime;",
    "use time::PrimitiveDateTime;",
)
patch_xml_test(
    VENDOR / "src/format/xml_db/mod.rs",
    r'chrono::NaiveDateTime::parse_from_str\("([^"]+)", "%Y-%m-%dT%H:%M:%S"\)\.unwrap\(\)',
    r'parse_datetime("\1")',
)

root_manifest_path = ROOT / "Cargo.toml"
root_manifest = root_manifest_path.read_text()
root_manifest = replace_once(
    root_manifest,
    'members = ["crates/vaultweft-core"]\nresolver = "2"',
    'members = ["crates/vaultweft-core"]\nexclude = ["vendor/keepass"]\nresolver = "2"',
    "workspace vendor exclusion",
)
root_manifest_path.write_text(root_manifest)

core_manifest_path = ROOT / "crates/vaultweft-core/Cargo.toml"
core_manifest = core_manifest_path.read_text()
core_manifest = replace_once(
    core_manifest,
    'keepass = { version = "=0.18.9", default-features = false }',
    'keepass = { version = "=0.18.9", path = "../../vendor/keepass", default-features = false }',
    "core keepass dependency",
)
core_manifest = replace_once(
    core_manifest,
    'keepass = { version = "=0.18.9", default-features = false, features = ["save_kdbx4"] }',
    'keepass = { version = "=0.18.9", path = "../../vendor/keepass", default-features = false, features = ["save_kdbx4"] }',
    "test keepass dependency",
)
core_manifest = replace_once(core_manifest, 'chrono = "=0.4.46"', 'time = { version = "=0.3.55", default-features = false, features = ["std", "formatting", "parsing", "macros", "serde"] }', "chrono dev dependency")
core_manifest = core_manifest.replace('uuid = "=1.18.1"', 'uuid = "=1.29.3"')
core_manifest_path.write_text(core_manifest)

test_path = ROOT / "crates/vaultweft-core/tests/kdbx41_upstream_features.rs"
test = test_path.read_text()
test = replace_once(test, "use chrono::NaiveDate;", "use time::macros::datetime;", "upstream test chrono import")
test = replace_once(
    test,
    '''fn fixed_time() -> chrono::NaiveDateTime {
    NaiveDate::from_ymd_opt(2024, 6, 15)
        .unwrap()
        .and_hms_opt(12, 30, 45)
        .unwrap()
}''',
    '''fn fixed_time() -> time::PrimitiveDateTime {
    datetime!(2024-06-15 12:30:45)
}''',
    "upstream test fixed timestamp",
)
test_path.write_text(test)

deny_path = ROOT / "deny.toml"
deny = deny_path.read_text()
deny = replace_once(
    deny,
    'highlight = "all"',
    '''highlight = "all"
# Exact duplicate versions retained only where upstream constraints are incompatible.
# base64 0.22.1 is required by rust-argon2; keepass uses base64 0.23.1.
# syn 2.0.119 is used by zeroize/windows macros while serde uses syn 3.
skip = [
    { crate = "base64@0.22.1", reason = "rust-argon2 3.0.0 requires base64 0.22; keepass uses 0.23" },
    { crate = "syn@2.0.119", reason = "proc-macro ecosystem dependencies currently require syn 2 and syn 3" },
]''',
    "cargo-deny duplicate exceptions",
)
deny_path.write_text(deny)

notice_path = ROOT / "THIRD_PARTY_NOTICES.md"
notice = notice_path.read_text()
notice += """

## Vendored keepass-rs 0.18.9

The source in vendor/keepass is based on sseemayer/keepass-rs v0.18.9,
upstream commit 4abbda8b4c2610695b421f5101098000c1fd349f. It is licensed under
MIT; the complete upstream license is retained at vendor/keepass/LICENSE.
Vaultweft replaces the unmaintained chrono date/time dependency with time while
retaining the upstream KDBX parser and writer implementation.
"""
notice_path.write_text(notice)

for path in [manifest_path, *VENDOR.joinpath("src").rglob("*.rs")]:
    if "chrono" in path.read_text(errors="replace"):
        raise SystemExit(f"chrono reference remains in {path.relative_to(ROOT)}")

subprocess.run(
    ["cargo", "fmt", "--manifest-path", str(VENDOR / "Cargo.toml"), "--all"],
    cwd=ROOT,
    check=True,
)

print("Vendored pinned keepass-rs 0.18.9 with time-based timestamp handling.")
