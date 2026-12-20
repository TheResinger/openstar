//! Decompression for archive payloads (uncompressed / zlib / raw LZMA).

use std::io::Read;

use crate::{Compression, Result, VfsError};

/// Decompress a raw archive block to its stored contents.
///
/// `uncompressed_size` comes from the file's index record and is authoritative
/// for LZMA, which is stored as a headerless raw stream. `what` is only called
/// to build an error message.
pub fn decompress(
    raw: &[u8],
    compression: Compression,
    uncompressed_size: u64,
    what: impl FnOnce() -> String,
) -> Result<Vec<u8>> {
    // Some records mislabel LZMA data; the canonical LZMA properties byte 0x5D
    // (lc=3, lp=0, pb=2) is a reliable tell.
    let mut compression = compression;
    if !matches!(compression, Compression::ZLib | Compression::Lzma)
        && raw.len() > 5
        && raw[0] == 0x5D
    {
        compression = Compression::Lzma;
    }

    match compression {
        Compression::ZLib => inflate_zlib(raw, uncompressed_size, what),
        Compression::Lzma => inflate_lzma(raw, uncompressed_size, what),
        // Uncompressed, or an unknown scheme we can only pass through.
        _ => Ok(raw.to_vec()),
    }
}

fn capacity_hint(uncompressed_size: u64) -> usize {
    // Pre-size the output, but don't trust a wild size field enough to reserve
    // gigabytes before a single byte is decoded.
    uncompressed_size.min(64 * 1024 * 1024) as usize
}

fn inflate_zlib(raw: &[u8], uncompressed_size: u64, what: impl FnOnce() -> String) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(capacity_hint(uncompressed_size));
    flate2::read::ZlibDecoder::new(raw)
        .read_to_end(&mut out)
        .map_err(|e| VfsError::Decompress {
            what: what(),
            detail: e.to_string(),
        })?;
    Ok(out)
}

fn inflate_lzma(raw: &[u8], uncompressed_size: u64, what: impl FnOnce() -> String) -> Result<Vec<u8>> {
    if raw.len() <= 5 {
        return Err(VfsError::Decompress {
            what: what(),
            detail: format!("LZMA block is only {} bytes", raw.len()),
        });
    }

    // WildStar stores `[5-byte props][stream]` with no size field: props are
    // 1 lclppb byte and a 4-byte dictionary size, and the uncompressed size
    // comes from the index record.
    let lclppb = raw[0];
    // Clamp the dictionary size down to the output window so a bloated dict
    // field can't force a huge allocation.
    let dict = u32::from_le_bytes([raw[1], raw[2], raw[3], raw[4]]);
    let window = std::cmp::max(uncompressed_size.min(u32::MAX as u64) as u32, 1 << 12);
    let dict = dict.min(window);

    let fail = |detail: String| VfsError::Decompress { what: what(), detail };
    let mut out = Vec::with_capacity(capacity_hint(uncompressed_size));
    match lzma_rust2::LzmaReader::new_with_props(&raw[5..], uncompressed_size, lclppb, dict, None) {
        Ok(mut reader) => match reader.read_to_end(&mut out) {
            Ok(_) => Ok(out),
            Err(e) => Err(fail(e.to_string())),
        },
        Err(e) => Err(fail(e.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    const PAYLOAD: &[u8] =
        b"WildStar archive payload \x00\x01\x02 repeated repeated repeated repeated.";

    #[test]
    fn passes_uncompressed_through() {
        let out = decompress(PAYLOAD, Compression::Uncompressed, PAYLOAD.len() as u64, || {
            "x".into()
        })
        .unwrap();
        assert_eq!(out, PAYLOAD);
    }

    #[test]
    fn roundtrips_zlib() {
        let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(PAYLOAD).unwrap();
        let compressed = enc.finish().unwrap();

        let out =
            decompress(&compressed, Compression::ZLib, PAYLOAD.len() as u64, || "x".into()).unwrap();
        assert_eq!(out, PAYLOAD);
    }

    /// `data` as WildStar stores LZMA: the encoder's 13-byte `.lzma` header (5 props + 8 size) without the size.
    fn raw_lzma(data: &[u8]) -> Vec<u8> {
        let options = lzma_rust2::LzmaOptions::default();
        let mut w = lzma_rust2::LzmaWriter::new_use_header(Vec::new(), &options, Some(data.len() as u64)).unwrap();
        w.write_all(data).unwrap();
        let alone = w.finish().unwrap();
        let mut raw = Vec::new();
        raw.extend_from_slice(&alone[0..5]);
        raw.extend_from_slice(&alone[13..]);
        raw
    }

    #[test]
    fn roundtrips_raw_lzma() {
        let raw = raw_lzma(PAYLOAD);

        let out =
            decompress(&raw, Compression::Lzma, PAYLOAD.len() as u64, || "x".into()).unwrap();
        assert_eq!(out, PAYLOAD);
    }

    #[test]
    fn detects_lzma_by_0x5d_when_mislabeled() {
        let raw = raw_lzma(PAYLOAD);
        assert_eq!(raw[0], 0x5D, "default props byte should be 0x5D");

        // Labelled Unknown(0), but the 0x5D tell routes it to LZMA.
        let out =
            decompress(&raw, Compression::Unknown(0), PAYLOAD.len() as u64, || "x".into()).unwrap();
        assert_eq!(out, PAYLOAD);
    }
}
