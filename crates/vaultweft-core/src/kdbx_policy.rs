//! Resource limits applied before invoking the upstream KDBX parser.
//!
//! The upstream parser performs KDF work before keyed header authentication.
//! This preflight therefore rejects hostile KDF parameters before calling it.

use std::{collections::HashMap, error::Error, fmt};

const KDBX_SIGNATURE_1: [u8; 4] = [0x03, 0xD9, 0xA2, 0x9A];
const KDBX_SIGNATURE_2: [u8; 4] = [0x67, 0xFB, 0x4B, 0xB5];
const HEADER_END_ID: u8 = 0;
const HEADER_KDF_PARAMS_ID: u8 = 11;
const KDBX3_TRANSFORM_SEED_ID: u8 = 5;
const KDBX3_TRANSFORM_ROUNDS_ID: u8 = 6;
const HEADER_END_MARKER: [u8; 4] = [0x0D, 0x0A, 0x0D, 0x0A];
const VARIANT_DICTIONARY_MAJOR: u8 = 1;
const TYPE_U32: u8 = 0x04;
const TYPE_U64: u8 = 0x05;
const TYPE_BYTES: u8 = 0x42;

const AES_KDF_UUID: [u8; 16] = [
    0xC9, 0xD9, 0xF3, 0x9A, 0x62, 0x8A, 0x44, 0x60, 0xBF, 0x74, 0x0D, 0x08, 0xC1, 0x8A, 0x4F, 0xEA,
];
const ARGON2D_UUID: [u8; 16] = [
    0xEF, 0x63, 0x6D, 0xDF, 0x8C, 0x29, 0x44, 0x4B, 0x91, 0xF7, 0xA9, 0xA4, 0x03, 0xE3, 0x0A, 0x0C,
];
const ARGON2ID_UUID: [u8; 16] = [
    0x9E, 0x29, 0x8B, 0x19, 0x56, 0xDB, 0x47, 0x73, 0xB2, 0x3D, 0xFC, 0x3E, 0xC6, 0xF0, 0xA1, 0xE6,
];

/// Local resource budget for opening KDBX files.
///
/// These limits are deliberately lower than the format's theoretical maxima.
/// They are configurable so an application can make an explicit, informed
/// trade-off for unusually large or expensive databases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdbxResourcePolicy {
    /// Maximum complete KDBX input size.
    pub max_input_bytes: usize,
    /// Maximum bytes consumed by the outer header, including the version.
    pub max_header_bytes: usize,
    /// Maximum size of the KDF variant dictionary.
    pub max_variant_dictionary_bytes: usize,
    /// Maximum Argon2 memory cost in bytes.
    pub max_argon2_memory_bytes: u64,
    /// Maximum Argon2 iteration count.
    pub max_argon2_iterations: u64,
    /// Maximum Argon2 parallelism.
    pub max_argon2_parallelism: u32,
    /// Maximum AES-KDF rounds.
    pub max_aes_kdf_rounds: u64,
    /// Maximum KDF salt length in bytes.
    pub max_kdf_salt_bytes: usize,
}

impl Default for KdbxResourcePolicy {
    fn default() -> Self {
        Self {
            max_input_bytes: 512 * 1024 * 1024,
            max_header_bytes: 1024 * 1024,
            max_variant_dictionary_bytes: 64 * 1024,
            max_argon2_memory_bytes: 512 * 1024 * 1024,
            max_argon2_iterations: 10,
            max_argon2_parallelism: 8,
            max_aes_kdf_rounds: 50_000_000,
            max_kdf_salt_bytes: 1024,
        }
    }
}

/// A KDBX file exceeded the local resource policy or had a malformed KDF header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KdbxPolicyError {
    /// The input exceeds the configured maximum.
    InputTooLarge { actual: usize, maximum: usize },
    /// The outer header is malformed or incomplete.
    MalformedHeader(&'static str),
    /// The KDF variant dictionary is malformed.
    MalformedVariantDictionary(&'static str),
    /// The KDF is not one of the built-in KDFs supported by this policy.
    UnsupportedKdf,
    /// A KDF parameter exceeds the configured budget.
    ParameterTooLarge {
        parameter: &'static str,
        actual: u64,
        maximum: u64,
    },
    /// A KDF parameter is outside the format's valid range.
    InvalidParameter(&'static str),
}

impl fmt::Display for KdbxPolicyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InputTooLarge { actual, maximum } => {
                write!(
                    f,
                    "KDBX input is {actual} bytes; policy maximum is {maximum}"
                )
            }
            Self::MalformedHeader(reason) => write!(f, "malformed KDBX header: {reason}"),
            Self::MalformedVariantDictionary(reason) => {
                write!(f, "malformed KDBX KDF dictionary: {reason}")
            }
            Self::UnsupportedKdf => write!(f, "KDBX KDF is not supported by the resource policy"),
            Self::ParameterTooLarge {
                parameter,
                actual,
                maximum,
            } => {
                write!(
                    f,
                    "KDBX {parameter} value {actual} exceeds policy maximum {maximum}"
                )
            }
            Self::InvalidParameter(parameter) => {
                write!(f, "KDBX KDF parameter {parameter} is invalid")
            }
        }
    }
}

impl Error for KdbxPolicyError {}

type VariantValues<'a> = HashMap<&'a str, (u8, &'a [u8])>;

/// Validate KDBX 4.x resource parameters before the upstream parser runs.
pub(crate) fn validate_input(
    data: &[u8],
    policy: &KdbxResourcePolicy,
) -> Result<(), KdbxPolicyError> {
    if data.len() > policy.max_input_bytes {
        return Err(KdbxPolicyError::InputTooLarge {
            actual: data.len(),
            maximum: policy.max_input_bytes,
        });
    }

    if data.len() < 12
        || data.get(0..4) != Some(KDBX_SIGNATURE_1.as_slice())
        || data.get(4..8) != Some(KDBX_SIGNATURE_2.as_slice())
    {
        // Other formats and malformed short inputs are handled by the upstream parser.
        return Ok(());
    }

    let version = read_u32(data, 8).ok_or(KdbxPolicyError::MalformedHeader("missing version"))?;
    match version >> 16 {
        3 => return validate_kdbx3_header(data, policy),
        4 => {}
        _ => return Ok(()),
    }

    let mut position = 12_usize;
    let mut kdf_seen = false;
    let mut end_seen = false;

    loop {
        if position > policy.max_header_bytes {
            return Err(KdbxPolicyError::MalformedHeader(
                "header exceeds policy limit",
            ));
        }
        let field_id = *data.get(position).ok_or(KdbxPolicyError::MalformedHeader(
            "missing end-of-header field",
        ))?;
        let length_start = position
            .checked_add(1)
            .ok_or(KdbxPolicyError::MalformedHeader("header offset overflow"))?;
        let length_end = length_start
            .checked_add(4)
            .ok_or(KdbxPolicyError::MalformedHeader("header offset overflow"))?;
        let field_length = read_u32(data, length_start)
            .ok_or(KdbxPolicyError::MalformedHeader("truncated field length"))?
            as usize;
        let value_start = length_end;
        let value_end = value_start
            .checked_add(field_length)
            .ok_or(KdbxPolicyError::MalformedHeader("field length overflow"))?;
        if value_end > data.len() || value_end > policy.max_header_bytes {
            return Err(KdbxPolicyError::MalformedHeader(
                "field exceeds available header bytes",
            ));
        }
        let value = data
            .get(value_start..value_end)
            .ok_or(KdbxPolicyError::MalformedHeader("truncated field value"))?;
        position = value_end;

        if field_id == HEADER_END_ID {
            if value != HEADER_END_MARKER {
                return Err(KdbxPolicyError::MalformedHeader(
                    "invalid end-of-header marker",
                ));
            }
            end_seen = true;
            break;
        }

        if field_id == HEADER_KDF_PARAMS_ID {
            if kdf_seen {
                return Err(KdbxPolicyError::MalformedHeader("duplicate KDF parameters"));
            }
            if value.len() > policy.max_variant_dictionary_bytes {
                return Err(KdbxPolicyError::MalformedVariantDictionary(
                    "dictionary exceeds policy limit",
                ));
            }
            validate_kdf_dictionary(value, policy)?;
            kdf_seen = true;
        }
    }

    if !end_seen || !kdf_seen {
        return Err(KdbxPolicyError::MalformedHeader(
            "required header field missing",
        ));
    }

    Ok(())
}

fn validate_kdbx3_header(data: &[u8], policy: &KdbxResourcePolicy) -> Result<(), KdbxPolicyError> {
    let mut position = 12_usize;
    let mut transform_seed_seen = false;
    let mut rounds = None;
    let mut end_seen = false;

    loop {
        if position > policy.max_header_bytes {
            return Err(KdbxPolicyError::MalformedHeader(
                "KDBX 3 header exceeds policy limit",
            ));
        }
        let field_id = *data.get(position).ok_or(KdbxPolicyError::MalformedHeader(
            "missing KDBX 3 end-of-header field",
        ))?;
        let length_start = position
            .checked_add(1)
            .ok_or(KdbxPolicyError::MalformedHeader(
                "KDBX 3 header offset overflow",
            ))?;
        let length_end = length_start
            .checked_add(2)
            .ok_or(KdbxPolicyError::MalformedHeader(
                "KDBX 3 header offset overflow",
            ))?;
        let length_bytes: [u8; 2] = data
            .get(length_start..length_end)
            .ok_or(KdbxPolicyError::MalformedHeader(
                "truncated KDBX 3 field length",
            ))?
            .try_into()
            .map_err(|_| KdbxPolicyError::MalformedHeader("invalid KDBX 3 field length"))?;
        let field_length = u16::from_le_bytes(length_bytes) as usize;
        let value_end =
            length_end
                .checked_add(field_length)
                .ok_or(KdbxPolicyError::MalformedHeader(
                    "KDBX 3 field length overflow",
                ))?;
        if value_end > data.len() || value_end > policy.max_header_bytes {
            return Err(KdbxPolicyError::MalformedHeader(
                "KDBX 3 field exceeds available header bytes",
            ));
        }
        let value = data
            .get(length_end..value_end)
            .ok_or(KdbxPolicyError::MalformedHeader("truncated KDBX 3 field"))?;
        position = value_end;

        match field_id {
            0 => {
                if field_length != 0 {
                    return Err(KdbxPolicyError::MalformedHeader(
                        "KDBX 3 end-of-header field must be empty",
                    ));
                }
                end_seen = true;
                break;
            }
            KDBX3_TRANSFORM_SEED_ID => {
                if transform_seed_seen || value.len() != 32 {
                    return Err(KdbxPolicyError::InvalidParameter(
                        "KDBX 3 AES-KDF transform seed",
                    ));
                }
                transform_seed_seen = true;
            }
            KDBX3_TRANSFORM_ROUNDS_ID => {
                if rounds.is_some() || value.len() != 8 {
                    return Err(KdbxPolicyError::InvalidParameter(
                        "KDBX 3 AES-KDF transform rounds",
                    ));
                }
                let bytes: [u8; 8] = value.try_into().map_err(|_| {
                    KdbxPolicyError::InvalidParameter("KDBX 3 AES-KDF transform rounds")
                })?;
                rounds = Some(u64::from_le_bytes(bytes));
            }
            _ => {}
        }
    }

    if !end_seen || !transform_seed_seen {
        return Err(KdbxPolicyError::MalformedHeader(
            "required KDBX 3 header field missing",
        ));
    }
    let rounds = rounds.ok_or(KdbxPolicyError::MalformedHeader(
        "KDBX 3 transform rounds missing",
    ))?;
    if rounds == 0 {
        return Err(KdbxPolicyError::InvalidParameter(
            "KDBX 3 AES-KDF transform rounds",
        ));
    }
    if rounds > policy.max_aes_kdf_rounds {
        return Err(KdbxPolicyError::ParameterTooLarge {
            parameter: "KDBX 3 AES-KDF rounds",
            actual: rounds,
            maximum: policy.max_aes_kdf_rounds,
        });
    }

    Ok(())
}

fn validate_kdf_dictionary(
    data: &[u8],
    policy: &KdbxResourcePolicy,
) -> Result<(), KdbxPolicyError> {
    let version = read_u16(data, 0).ok_or(KdbxPolicyError::MalformedVariantDictionary(
        "missing version",
    ))?;
    if (version >> 8) as u8 != VARIANT_DICTIONARY_MAJOR {
        return Err(KdbxPolicyError::MalformedVariantDictionary(
            "unsupported major version",
        ));
    }

    let mut position = 2_usize;
    let mut values = HashMap::new();

    loop {
        let value_type = *data
            .get(position)
            .ok_or(KdbxPolicyError::MalformedVariantDictionary(
                "missing terminator",
            ))?;
        position += 1;

        if value_type == 0 {
            if position != data.len() {
                return Err(KdbxPolicyError::MalformedVariantDictionary(
                    "trailing bytes after terminator",
                ));
            }
            break;
        }

        let key_length = read_u32(data, position).ok_or(
            KdbxPolicyError::MalformedVariantDictionary("truncated key length"),
        )? as usize;
        position = position
            .checked_add(4)
            .ok_or(KdbxPolicyError::MalformedVariantDictionary(
                "key offset overflow",
            ))?;
        let key_end =
            position
                .checked_add(key_length)
                .ok_or(KdbxPolicyError::MalformedVariantDictionary(
                    "key length overflow",
                ))?;
        let key_bytes = data
            .get(position..key_end)
            .ok_or(KdbxPolicyError::MalformedVariantDictionary("truncated key"))?;
        let key = std::str::from_utf8(key_bytes)
            .map_err(|_| KdbxPolicyError::MalformedVariantDictionary("key is not UTF-8"))?;
        position = key_end;

        let value_length = read_u32(data, position).ok_or(
            KdbxPolicyError::MalformedVariantDictionary("truncated value length"),
        )? as usize;
        position = position
            .checked_add(4)
            .ok_or(KdbxPolicyError::MalformedVariantDictionary(
                "value offset overflow",
            ))?;
        let value_end = position.checked_add(value_length).ok_or(
            KdbxPolicyError::MalformedVariantDictionary("value length overflow"),
        )?;
        let value =
            data.get(position..value_end)
                .ok_or(KdbxPolicyError::MalformedVariantDictionary(
                    "truncated value",
                ))?;
        position = value_end;

        if values.insert(key, (value_type, value)).is_some() {
            return Err(KdbxPolicyError::MalformedVariantDictionary("duplicate key"));
        }
    }

    let uuid = typed_bytes(&values, "$UUID")?;
    if uuid.len() != 16 {
        return Err(KdbxPolicyError::InvalidParameter("$UUID"));
    }

    if uuid == AES_KDF_UUID {
        let rounds = typed_u64(&values, "R")?;
        if rounds == 0 {
            return Err(KdbxPolicyError::InvalidParameter("AES-KDF rounds"));
        }
        if rounds > policy.max_aes_kdf_rounds {
            return Err(KdbxPolicyError::ParameterTooLarge {
                parameter: "AES-KDF rounds",
                actual: rounds,
                maximum: policy.max_aes_kdf_rounds,
            });
        }
        let seed = typed_bytes(&values, "S")?;
        if seed.len() != 32 {
            return Err(KdbxPolicyError::InvalidParameter("AES-KDF seed"));
        }
        return Ok(());
    }

    if uuid == ARGON2D_UUID || uuid == ARGON2ID_UUID {
        let memory = typed_u64(&values, "M")?;
        let iterations = typed_u64(&values, "I")?;
        let parallelism = typed_u32(&values, "P")?;
        let version = typed_u32(&values, "V")?;
        let salt = typed_bytes(&values, "S")?;

        if memory < 8192 || memory % 1024 != 0 {
            return Err(KdbxPolicyError::InvalidParameter("Argon2 memory"));
        }
        if memory > policy.max_argon2_memory_bytes {
            return Err(KdbxPolicyError::ParameterTooLarge {
                parameter: "Argon2 memory bytes",
                actual: memory,
                maximum: policy.max_argon2_memory_bytes,
            });
        }
        if iterations == 0 {
            return Err(KdbxPolicyError::InvalidParameter("Argon2 iterations"));
        }
        if iterations > policy.max_argon2_iterations {
            return Err(KdbxPolicyError::ParameterTooLarge {
                parameter: "Argon2 iterations",
                actual: iterations,
                maximum: policy.max_argon2_iterations,
            });
        }
        if parallelism == 0 {
            return Err(KdbxPolicyError::InvalidParameter("Argon2 parallelism"));
        }
        if parallelism > policy.max_argon2_parallelism {
            return Err(KdbxPolicyError::ParameterTooLarge {
                parameter: "Argon2 parallelism",
                actual: u64::from(parallelism),
                maximum: u64::from(policy.max_argon2_parallelism),
            });
        }
        if version != 0x10 && version != 0x13 {
            return Err(KdbxPolicyError::InvalidParameter("Argon2 version"));
        }
        if salt.len() < 8 || salt.len() > policy.max_kdf_salt_bytes {
            return Err(KdbxPolicyError::InvalidParameter("Argon2 salt length"));
        }
        return Ok(());
    }

    Err(KdbxPolicyError::UnsupportedKdf)
}

fn typed_bytes<'a>(values: &'a VariantValues<'a>, key: &str) -> Result<&'a [u8], KdbxPolicyError> {
    let (value_type, value) = values
        .get(key)
        .copied()
        .ok_or(KdbxPolicyError::InvalidParameter("required KDF field"))?;
    if value_type != TYPE_BYTES {
        return Err(KdbxPolicyError::InvalidParameter("KDF byte-array type"));
    }
    Ok(value)
}

fn typed_u64(values: &VariantValues<'_>, key: &str) -> Result<u64, KdbxPolicyError> {
    let (value_type, value) = values
        .get(key)
        .copied()
        .ok_or(KdbxPolicyError::InvalidParameter("required KDF field"))?;
    if value_type != TYPE_U64 || value.len() != 8 {
        return Err(KdbxPolicyError::InvalidParameter("KDF UInt64 field"));
    }
    let bytes: [u8; 8] = value
        .try_into()
        .map_err(|_| KdbxPolicyError::InvalidParameter("KDF UInt64 field"))?;
    Ok(u64::from_le_bytes(bytes))
}

fn typed_u32(values: &VariantValues<'_>, key: &str) -> Result<u32, KdbxPolicyError> {
    let (value_type, value) = values
        .get(key)
        .copied()
        .ok_or(KdbxPolicyError::InvalidParameter("required KDF field"))?;
    if value_type != TYPE_U32 || value.len() != 4 {
        return Err(KdbxPolicyError::InvalidParameter("KDF UInt32 field"));
    }
    let bytes: [u8; 4] = value
        .try_into()
        .map_err(|_| KdbxPolicyError::InvalidParameter("KDF UInt32 field"))?;
    Ok(u32::from_le_bytes(bytes))
}

fn read_u16(data: &[u8], position: usize) -> Option<u16> {
    let end = position.checked_add(2)?;
    let bytes: [u8; 2] = data.get(position..end)?.try_into().ok()?;
    Some(u16::from_le_bytes(bytes))
}

fn read_u32(data: &[u8], position: usize) -> Option<u32> {
    let end = position.checked_add(4)?;
    let bytes: [u8; 4] = data.get(position..end)?.try_into().ok()?;
    Some(u32::from_le_bytes(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(value_type: u8, key: &str, value: &[u8], output: &mut Vec<u8>) {
        output.push(value_type);
        output.extend_from_slice(&(key.len() as u32).to_le_bytes());
        output.extend_from_slice(key.as_bytes());
        output.extend_from_slice(&(value.len() as u32).to_le_bytes());
        output.extend_from_slice(value);
    }

    fn argon_dictionary(memory: u64, iterations: u64, parallelism: u32) -> Vec<u8> {
        let mut output = vec![0x00, 0x01];
        field(TYPE_BYTES, "$UUID", &ARGON2ID_UUID, &mut output);
        field(TYPE_U64, "M", &memory.to_le_bytes(), &mut output);
        field(TYPE_U64, "I", &iterations.to_le_bytes(), &mut output);
        field(TYPE_U32, "P", &parallelism.to_le_bytes(), &mut output);
        field(TYPE_U32, "V", &0x13_u32.to_le_bytes(), &mut output);
        field(TYPE_BYTES, "S", &[7_u8; 32], &mut output);
        output.push(0);
        output
    }

    fn aes_dictionary(rounds: u64) -> Vec<u8> {
        let mut output = vec![0x00, 0x01];
        field(TYPE_BYTES, "$UUID", &AES_KDF_UUID, &mut output);
        field(TYPE_U64, "R", &rounds.to_le_bytes(), &mut output);
        field(TYPE_BYTES, "S", &[9_u8; 32], &mut output);
        output.push(0);
        output
    }

    fn kdbx4_header(dictionary: &[u8]) -> Vec<u8> {
        let mut output = vec![
            0x03,
            0xD9,
            0xA2,
            0x9A,
            0x67,
            0xFB,
            0x4B,
            0xB5,
            0x01,
            0x00,
            0x04,
            0x00,
            HEADER_KDF_PARAMS_ID,
        ];
        output.extend_from_slice(&(dictionary.len() as u32).to_le_bytes());
        output.extend_from_slice(dictionary);
        output.push(HEADER_END_ID);
        output.extend_from_slice(&4_u32.to_le_bytes());
        output.extend_from_slice(&HEADER_END_MARKER);
        output
    }

    fn kdbx3_header(rounds: u64) -> Vec<u8> {
        let mut output = vec![
            0x03,
            0xD9,
            0xA2,
            0x9A,
            0x67,
            0xFB,
            0x4B,
            0xB5,
            0x01,
            0x00,
            0x03,
            0x00,
            KDBX3_TRANSFORM_SEED_ID,
        ];
        output.extend_from_slice(&32_u16.to_le_bytes());
        output.extend_from_slice(&[0x11_u8; 32]);
        output.push(KDBX3_TRANSFORM_ROUNDS_ID);
        output.extend_from_slice(&8_u16.to_le_bytes());
        output.extend_from_slice(&rounds.to_le_bytes());
        output.push(0);
        output.extend_from_slice(&0_u16.to_le_bytes());
        output
    }

    #[test]
    fn accepts_reasonable_kdbx3_aes_kdf_rounds() {
        let data = kdbx3_header(600_000);
        assert!(validate_input(&data, &KdbxResourcePolicy::default()).is_ok());
    }

    #[test]
    fn rejects_kdbx3_aes_kdf_rounds_above_policy() {
        let data = kdbx3_header(50_000_001);
        assert!(matches!(
            validate_input(&data, &KdbxResourcePolicy::default()),
            Err(KdbxPolicyError::ParameterTooLarge {
                parameter: "KDBX 3 AES-KDF rounds",
                ..
            })
        ));
    }

    #[test]
    fn accepts_reasonable_argon2id_parameters() {
        let data = kdbx4_header(&argon_dictionary(64 * 1024 * 1024, 3, 4));
        assert!(validate_input(&data, &KdbxResourcePolicy::default()).is_ok());
    }

    #[test]
    fn rejects_argon2_memory_above_policy_before_upstream_parse() {
        let data = kdbx4_header(&argon_dictionary(1024 * 1024 * 1024, 3, 4));
        assert!(matches!(
            validate_input(&data, &KdbxResourcePolicy::default()),
            Err(KdbxPolicyError::ParameterTooLarge {
                parameter: "Argon2 memory bytes",
                ..
            })
        ));
    }

    #[test]
    fn rejects_argon2_iteration_count_above_policy() {
        let data = kdbx4_header(&argon_dictionary(64 * 1024 * 1024, 11, 4));
        assert!(matches!(
            validate_input(&data, &KdbxResourcePolicy::default()),
            Err(KdbxPolicyError::ParameterTooLarge {
                parameter: "Argon2 iterations",
                ..
            })
        ));
    }

    #[test]
    fn rejects_argon2_parallelism_above_policy() {
        let data = kdbx4_header(&argon_dictionary(64 * 1024 * 1024, 3, 9));
        assert!(matches!(
            validate_input(&data, &KdbxResourcePolicy::default()),
            Err(KdbxPolicyError::ParameterTooLarge {
                parameter: "Argon2 parallelism",
                ..
            })
        ));
    }

    #[test]
    fn rejects_aes_kdf_rounds_above_policy() {
        let data = kdbx4_header(&aes_dictionary(50_000_001));
        assert!(matches!(
            validate_input(&data, &KdbxResourcePolicy::default()),
            Err(KdbxPolicyError::ParameterTooLarge {
                parameter: "AES-KDF rounds",
                ..
            })
        ));
    }

    #[test]
    fn rejects_truncated_header_and_duplicate_kdf_field() {
        let mut truncated = kdbx4_header(&argon_dictionary(64 * 1024 * 1024, 3, 4));
        truncated.pop();
        assert!(validate_input(&truncated, &KdbxResourcePolicy::default()).is_err());

        let mut duplicate = kdbx4_header(&argon_dictionary(64 * 1024 * 1024, 3, 4));
        let end = duplicate.len() - 9;
        let original = duplicate[12..end].to_vec();
        duplicate.splice(end.., original);
        duplicate.push(HEADER_END_ID);
        duplicate.extend_from_slice(&4_u32.to_le_bytes());
        duplicate.extend_from_slice(&HEADER_END_MARKER);
        assert!(validate_input(&duplicate, &KdbxResourcePolicy::default()).is_err());
    }

    #[test]
    fn rejects_input_above_policy() {
        let policy = KdbxResourcePolicy {
            max_input_bytes: 12,
            ..KdbxResourcePolicy::default()
        };
        let data = kdbx4_header(&argon_dictionary(64 * 1024 * 1024, 3, 4));
        assert!(matches!(
            validate_input(&data, &policy),
            Err(KdbxPolicyError::InputTooLarge { .. })
        ));
    }
}
