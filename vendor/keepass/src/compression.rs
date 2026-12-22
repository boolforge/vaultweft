use flate2::read::GzDecoder;
#[cfg(feature = "save_kdbx4")]
use flate2::write::GzEncoder;
#[cfg(feature = "save_kdbx4")]
use flate2::Compression as Flate2Compression;
use std::convert::TryFrom;
use std::io::Read;
#[cfg(feature = "save_kdbx4")]
use std::io::Write;

/// Default maximum size for a decompressed KDBX payload or attachment.
pub const MAX_DECOMPRESSED_BYTES: usize = 128 * 1024 * 1024;

pub trait Compression {
    #[cfg(feature = "save_kdbx4")]
    fn compress(&self, in_buffer: &[u8]) -> Result<Vec<u8>, std::io::Error>;
    fn decompress(&self, in_buffer: &[u8]) -> Result<Vec<u8>, std::io::Error>;
    /// Decompress without allowing the output buffer to exceed the supplied limit.
    fn decompress_with_limit(
        &self,
        in_buffer: &[u8],
        max_output_bytes: usize,
    ) -> Result<Vec<u8>, std::io::Error>;
}

pub struct NoCompression;

impl Compression for NoCompression {
    #[cfg(feature = "save_kdbx4")]
    fn compress(&self, in_buffer: &[u8]) -> Result<Vec<u8>, std::io::Error> {
        Ok(in_buffer.to_vec())
    }
    fn decompress(&self, in_buffer: &[u8]) -> Result<Vec<u8>, std::io::Error> {
        self.decompress_with_limit(in_buffer, MAX_DECOMPRESSED_BYTES)
    }
    fn decompress_with_limit(
        &self,
        in_buffer: &[u8],
        max_output_bytes: usize,
    ) -> Result<Vec<u8>, std::io::Error> {
        if in_buffer.len() > max_output_bytes {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "decompressed KDBX payload exceeds the configured limit",
            ));
        }
        Ok(in_buffer.to_vec())
    }
}

pub struct GZipCompression;

impl Compression for GZipCompression {
    #[cfg(feature = "save_kdbx4")]
    fn compress(&self, in_buffer: &[u8]) -> Result<Vec<u8>, std::io::Error> {
        let mut res = Vec::new();
        let mut encoder = GzEncoder::new(&mut res, Flate2Compression::default());
        encoder.write_all(in_buffer)?;
        encoder.flush()?;
        encoder.finish()?;
        Ok(res)
    }
    fn decompress(&self, in_buffer: &[u8]) -> Result<Vec<u8>, std::io::Error> {
        self.decompress_with_limit(in_buffer, MAX_DECOMPRESSED_BYTES)
    }
    fn decompress_with_limit(
        &self,
        in_buffer: &[u8],
        max_output_bytes: usize,
    ) -> Result<Vec<u8>, std::io::Error> {
        let limit = u64::try_from(max_output_bytes)
            .unwrap_or(u64::MAX)
            .saturating_add(1);
        let mut res = Vec::new();
        let decoder = GzDecoder::new(in_buffer);
        decoder.take(limit).read_to_end(&mut res)?;
        if res.len() > max_output_bytes {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "decompressed KDBX payload exceeds the configured limit",
            ));
        }
        Ok(res)
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod bounded_decompression_tests {
    use super::{Compression, GZipCompression, NoCompression};

    const GZIP_PAYLOAD: &[u8] = &[
        31, 139, 8, 0, 0, 0, 0, 0, 2, 255, 43, 75, 44, 205, 41, 41, 79, 77, 43, 81, 72, 202, 47,
        205, 75, 73, 77, 81, 72, 73, 77, 206, 207, 45, 40, 74, 45, 46, 206, 204, 207, 83, 40, 74,
        77, 135, 49, 203, 6, 90, 41, 0, 121, 115, 43, 187, 172, 0, 0, 0,
    ];

    #[test]
    fn gzip_decompression_accepts_output_at_limit() {
        let output = GZipCompression
            .decompress_with_limit(GZIP_PAYLOAD, 172)
            .expect("payload exactly at the limit should be accepted");
        assert_eq!(output.len(), 172);
    }

    #[test]
    fn gzip_decompression_rejects_output_over_limit() {
        let error = GZipCompression
            .decompress_with_limit(GZIP_PAYLOAD, 171)
            .expect_err("payload over the limit must be rejected");
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    }

    #[test]
    fn gzip_compression_bomb_is_rejected_at_output_budget() {
        use flate2::{write::GzEncoder, Compression as GzipLevel};
        use std::io::Write;

        let mut encoder = GzEncoder::new(Vec::new(), GzipLevel::default());
        encoder
            .write_all(&vec![0_u8; 1024 * 1024])
            .expect("test payload should compress");
        let compressed = encoder.finish().expect("gzip stream should finish");

        let error = GZipCompression
            .decompress_with_limit(&compressed, 64 * 1024)
            .expect_err("highly compressible payload must not exceed the output budget");
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    }

    #[test]
    fn uncompressed_payload_is_checked_before_copying() {
        assert!(NoCompression.decompress_with_limit(b"1234", 4).is_ok());
        let error = NoCompression
            .decompress_with_limit(b"12345", 4)
            .expect_err("oversized uncompressed payload must be rejected");
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    }
}
