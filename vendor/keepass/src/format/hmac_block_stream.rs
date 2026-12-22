use byteorder::{ByteOrder, LittleEndian};
use hex_literal::hex;
use hybrid_array::{typenum::U64, Array as GenericArray};
use thiserror::Error;

pub const HMAC_KEY_END: [u8; 1] = hex!("01");

/// Read from a HMAC block stream into a raw buffer
pub(crate) fn read_hmac_block_stream(
    data: &[u8],
    key: &GenericArray<u8, U64>,
    max_output_bytes: usize,
) -> Result<Vec<u8>, BlockStreamError> {
    // keepassxc src/streams/HmacBlockStream.cpp

    let mut out = Vec::new();

    let mut pos = 0;
    let mut block_index: u64 = 0;

    while pos < data.len() {
        let hmac_end = pos.checked_add(32).ok_or(BlockStreamError::Eof)?;
        let size_end = hmac_end.checked_add(4).ok_or(BlockStreamError::Eof)?;
        let hmac = data.get(pos..hmac_end).ok_or(BlockStreamError::Eof)?;
        let size_bytes = data.get(hmac_end..size_end).ok_or(BlockStreamError::Eof)?;
        let size = LittleEndian::read_u32(size_bytes) as usize;
        let block_end = size_end.checked_add(size).ok_or(BlockStreamError::Eof)?;
        let block = data.get(size_end..block_end).ok_or(BlockStreamError::Eof)?;

        // verify block hmac
        let hmac_block_key = get_hmac_block_key(block_index, key);
        let mut block_index_buf = [0u8; 8];
        LittleEndian::write_u64(&mut block_index_buf, block_index);

        #[allow(clippy::expect_used)]
        // Block stream key is always correctly sized, so this can't fail
        if hmac
            != crate::crypt::calculate_hmac(&[&block_index_buf, size_bytes, block], &hmac_block_key)
                .expect("Block stream key always correctly sized")
                .as_slice()
        {
            return Err(BlockStreamError::BlockHashMismatch { block_index });
        }

        pos = block_end;
        block_index = block_index.checked_add(1).ok_or(BlockStreamError::Eof)?;

        if size == 0 {
            break;
        }

        let new_len = out
            .len()
            .checked_add(size)
            .ok_or(BlockStreamError::OutputTooLarge {
                maximum: max_output_bytes,
            })?;
        if new_len > max_output_bytes {
            return Err(BlockStreamError::OutputTooLarge {
                maximum: max_output_bytes,
            });
        }
        out.try_reserve(size)
            .map_err(|_| BlockStreamError::AllocationFailed)?;
        out.extend_from_slice(block);
    }

    Ok(out)
}

#[cfg(feature = "save_kdbx4")]
/// Write a raw buffer as a HMAC block stream
pub(crate) fn write_hmac_block_stream(data: &[u8], key: &GenericArray<u8, U64>) -> Vec<u8> {
    let mut out = Vec::new();

    let mut pos = 0;
    let mut block_index = 0;

    while pos < data.len() {
        let size = data.len() - pos;

        #[allow(clippy::indexing_slicing)] // we check slice length at the beginning of the loop
        let block = &data[pos..(pos + size)];

        let mut size_bytes: Vec<u8> = vec![0; 4];
        LittleEndian::write_u32(&mut size_bytes, size as u32);

        // Generate block hmac
        let hmac_block_key = get_hmac_block_key(block_index, key);
        let mut block_index_buf = [0u8; 8];
        LittleEndian::write_u64(&mut block_index_buf, block_index);

        #[allow(clippy::expect_used)]
        // Block stream key is always correctly sized, so this can't fail
        let hmac =
            crate::crypt::calculate_hmac(&[&block_index_buf, &size_bytes, block], &hmac_block_key)
                .expect("Block stream key always correctly sized");

        pos += 36 + size;
        block_index += 1;

        out.extend_from_slice(&hmac);
        out.extend_from_slice(&size_bytes);
        out.extend_from_slice(block);
    }

    // the end of the HMAC block stream should be an empty block, but with a valid HMAC
    let hmac_block_key = get_hmac_block_key(block_index, key);
    let mut block_index_buf = [0u8; 8];
    LittleEndian::write_u64(&mut block_index_buf, block_index);

    let size_bytes = vec![0; 4];

    #[allow(clippy::expect_used)] // Block stream key is always correctly sized, so this can't fail
    let hmac = crate::crypt::calculate_hmac(&[&block_index_buf, &size_bytes, &[]], &hmac_block_key)
        .expect("Block stream key always correctly sized");

    out.extend_from_slice(&hmac);
    out.extend_from_slice(&size_bytes);

    out
}

pub(crate) fn get_hmac_block_key(
    block_index: u64,
    key: &GenericArray<u8, U64>,
) -> GenericArray<u8, U64> {
    let mut buf = [0u8; 8];
    LittleEndian::write_u64(&mut buf, block_index);
    crate::crypt::calculate_sha512(&[&buf, key])
}

/// Errors reading from the HMAC block stream
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum BlockStreamError {
    /// The HMAC of a block did not match the expected value, indicating that the data may be
    /// corrupted or tampered with.
    #[error("Block hash mismatch for block {}", block_index)]
    BlockHashMismatch {
        /// The index of the block that failed the HMAC verification
        block_index: u64,
    },

    /// The end of the file was reached unexpectedly while reading a block, indicating that the
    /// data may be incomplete or corrupted.
    #[error("unexpected end of file")]
    Eof,

    /// The verified blocks would exceed the configured aggregate output limit.
    #[error("HMAC block stream exceeds the configured output limit of {maximum} bytes")]
    OutputTooLarge { maximum: usize },

    /// Memory allocation for a verified block failed.
    #[error("unable to allocate memory for HMAC block stream")]
    AllocationFailed,
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod bounded_block_stream_tests {
    use super::*;
    fn authenticated_stream(block: &[u8]) -> (Vec<u8>, GenericArray<u8, U64>) {
        let key = GenericArray::<u8, U64>::default();
        let size_bytes = u32::try_from(block.len())
            .expect("test block length fits u32")
            .to_le_bytes();
        let block_key = get_hmac_block_key(0, &key);
        let index = 0_u64.to_le_bytes();
        let hmac = crate::crypt::calculate_hmac(&[&index, &size_bytes, block], &block_key)
            .expect("valid HMAC key");

        let mut stream = Vec::new();
        stream.extend_from_slice(hmac.as_slice());
        stream.extend_from_slice(&size_bytes);
        stream.extend_from_slice(block);
        (stream, key)
    }

    #[test]
    fn accepts_authenticated_blocks_at_aggregate_limit() {
        let (stream, key) = authenticated_stream(b"four");
        let output = read_hmac_block_stream(&stream, &key, 4)
            .expect("authenticated output at the limit should be accepted");
        assert_eq!(output, b"four");
    }

    #[test]
    fn rejects_authenticated_blocks_over_aggregate_limit() {
        let (stream, key) = authenticated_stream(b"four");
        assert!(matches!(
            read_hmac_block_stream(&stream, &key, 3),
            Err(BlockStreamError::OutputTooLarge { maximum: 3 })
        ));
    }

    #[test]
    fn enforces_aggregate_limit_across_multiple_authenticated_blocks() {
        let key = GenericArray::<u8, U64>::default();
        let mut stream = Vec::new();

        for (index, block) in [b"four".as_slice(), b"five".as_slice()]
            .into_iter()
            .enumerate()
        {
            let index = u64::try_from(index).expect("test block index fits u64");
            let index_bytes = index.to_le_bytes();
            let size_bytes = u32::try_from(block.len())
                .expect("test block length fits u32")
                .to_le_bytes();
            let block_key = get_hmac_block_key(index, &key);
            let hmac =
                crate::crypt::calculate_hmac(&[&index_bytes, &size_bytes, block], &block_key)
                    .expect("valid HMAC key");
            stream.extend_from_slice(hmac.as_slice());
            stream.extend_from_slice(&size_bytes);
            stream.extend_from_slice(block);
        }

        // KDBX block streams end with an authenticated empty block.
        let index = 2_u64.to_le_bytes();
        let size_bytes = 0_u32.to_le_bytes();
        let block_key = get_hmac_block_key(2, &key);
        let hmac = crate::crypt::calculate_hmac(&[&index, &size_bytes, &[]], &block_key)
            .expect("valid terminator HMAC key");
        stream.extend_from_slice(hmac.as_slice());
        stream.extend_from_slice(&size_bytes);

        let output = read_hmac_block_stream(&stream, &key, 9)
            .expect("two authenticated blocks at aggregate limit should be accepted");
        assert_eq!(output, b"fourfive");
        assert!(matches!(
            read_hmac_block_stream(&stream, &key, 8),
            Err(BlockStreamError::OutputTooLarge { maximum: 8 })
        ));
    }

    #[test]
    fn rejects_truncated_block_headers_without_panicking() {
        let key = GenericArray::<u8, U64>::default();
        assert!(matches!(
            read_hmac_block_stream(&[0_u8; 35], &key, 16),
            Err(BlockStreamError::Eof)
        ));
    }
}
