use base64::{engine::general_purpose as base64_engine, Engine as _};
use serde::{Deserialize, Serialize, Serializer};
use time::{format_description, macros::datetime, Duration, PrimitiveDateTime};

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
        Timestamp {
            mode: TimestampMode::Base64,
            time,
        }
    }

    pub fn new_iso8601(time: PrimitiveDateTime) -> Self {
        Timestamp {
            mode: TimestampMode::Iso8601,
            time,
        }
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

        let format = format_description::parse_borrowed::<1>(ISO8601_FORMAT)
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
                let timestamp = get_epoch_baseline() + Duration::seconds(i64::from_le_bytes(bytes));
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
                let format =
                    format_description::parse_borrowed::<1>(ISO8601_FORMAT)
                        .map_err(serde::ser::Error::custom)?;
                let value = self
                    .time
                    .format(&format)
                    .map_err(serde::ser::Error::custom)?;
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
        let format =
            format_description::parse_borrowed::<1>(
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
