//! Decompression for archive payloads (uncompressed / zlib / raw LZMA).

use std::io::{Cursor, Read};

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
    // (lc=3, lp=0, pb=2) is a reliable tell. Mirrors the reference loader.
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

    // WildStar stores `[5-byte props][stream]` with no size field. Rebuild the
    // `.lzma` "alone" header lzma-rs expects: props (1 lclppb + 4 dict), then an
    // 8-byte uncompressed size, then the stream.
    let mut props = [0u8; 5];
    props.copy_from_slice(&raw[0..5]);

    // Clamp the dictionary size down to the output window, as the reference
    // does, so a bloated dict field can't force a huge allocation.
    let dict = u32::from_le_bytes([props[1], props[2], props[3], props[4]]);
    let window = std::cmp::max(uncompressed_size.min(u32::MAX as u64) as u32, 1 << 12);
    if window < dict {
        props[1..5].copy_from_slice(&window.to_le_bytes());
    }

    let mut stream = Vec::with_capacity(raw.len() + 8);
    stream.extend_from_slice(&props);
    stream.extend_from_slice(&uncompressed_size.to_le_bytes());
    stream.extend_from_slice(&raw[5..]);

    let mut out = Vec::with_capacity(capacity_hint(uncompressed_size));
    lzma_rs::lzma_decompress(&mut Cursor::new(stream), &mut out).map_err(|e| {
        VfsError::Decompress {
            what: what(),
            detail: e.to_string(),
        }
    })?;
    Ok(out)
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

    #[test]
    fn roundtrips_raw_lzma() {
        // lzma-rs emits the 13-byte "alone" header (5 props + 8 size). Strip the
        // size to get WildStar's 5-byte-props-then-stream layout, which is what
        // our decoder reconstructs.
        let mut alone = Vec::new();
        lzma_rs::lzma_compress(&mut Cursor::new(PAYLOAD), &mut alone).unwrap();
        let mut raw = Vec::new();
        raw.extend_from_slice(&alone[0..5]);
        raw.extend_from_slice(&alone[13..]);

        let out =
            decompress(&raw, Compression::Lzma, PAYLOAD.len() as u64, || "x".into()).unwrap();
        assert_eq!(out, PAYLOAD);
    }

    #[test]
    fn detects_lzma_by_0x5d_when_mislabeled() {
        let mut alone = Vec::new();
        lzma_rs::lzma_compress(&mut Cursor::new(PAYLOAD), &mut alone).unwrap();
        let mut raw = Vec::new();
        raw.extend_from_slice(&alone[0..5]);
        raw.extend_from_slice(&alone[13..]);
        assert_eq!(raw[0], 0x5D, "default props byte should be 0x5D");

        // Labelled Unknown(0), but the 0x5D tell routes it to LZMA.
        let out =
            decompress(&raw, Compression::Unknown(0), PAYLOAD.len() as u64, || "x".into()).unwrap();
        assert_eq!(out, PAYLOAD);
    }
}
