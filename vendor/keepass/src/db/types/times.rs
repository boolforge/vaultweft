use time::{macros::datetime, OffsetDateTime, PrimitiveDateTime, Time};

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
