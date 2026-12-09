//! The KCAP container: a fixed header plus a block table. Both the `.index`
//! and the `.archive` are KCAP files; everything inside is addressed by an
//! index into the block table.

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::{Result, VfsError};

/// `KCAP` — the container signature (stored as these literal bytes on disk).
pub const MAGIC_KCAP: &[u8; 4] = b"KCAP";
/// `AIDX`, stored little-endian, so the bytes on disk read `XDIA`.
pub const MAGIC_AIDX: &[u8; 4] = b"XDIA";
/// `AARC`, stored little-endian, so the bytes on disk read `CRAA`.
pub const MAGIC_AARC: &[u8; 4] = b"CRAA";

/// 8 fixed bytes (magic + version) then a 548-byte body = 556-byte header.
pub const HEADER_LEN: usize = 8 + 548;
/// `blockTableOffset` (`u64`) lives at body offset 528.
const BLOCK_TABLE_OFFSET_FIELD: usize = 8 + 528;
/// `blockCount` (`u32`) lives at body offset 536.
const BLOCK_COUNT_FIELD: usize = 8 + 536;
/// Each block-table entry is `[u64 offset][u64 size]`.
pub const BLOCK_ENTRY_LEN: usize = 16;

/// A span of bytes within a KCAP file, named by its index in the block table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Block {
    pub offset: u64,
    pub size: u64,
}

pub fn u32_le(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

pub fn u64_le(bytes: &[u8], at: usize) -> u64 {
    let mut v = [0u8; 8];
    v.copy_from_slice(&bytes[at..at + 8]);
    u64::from_le_bytes(v)
}

/// Validate a KCAP header and return `(blockTableOffset, blockCount)`.
fn parse_header(header: &[u8], path: &Path) -> Result<(u64, u32)> {
    if header.len() < HEADER_LEN || &header[0..4] != MAGIC_KCAP {
        return Err(VfsError::BadSignature(path.to_path_buf()));
    }
    let version = u32_le(header, 4);
    if version != 1 {
        return Err(VfsError::BadVersion {
            path: path.to_path_buf(),
            version,
        });
    }
    Ok((
        u64_le(header, BLOCK_TABLE_OFFSET_FIELD),
        u32_le(header, BLOCK_COUNT_FIELD),
    ))
}

fn blocks_from_table(table: &[u8], count: u32) -> Vec<Block> {
    (0..count as usize)
        .map(|i| Block {
            offset: u64_le(table, i * BLOCK_ENTRY_LEN),
            size: u64_le(table, i * BLOCK_ENTRY_LEN + 8),
        })
        .collect()
}

/// Read the block table from a fully in-memory KCAP file (used for `.index`).
pub fn read_block_table_bytes(file: &[u8], path: &Path) -> Result<Vec<Block>> {
    let (table_off, count) = parse_header(file, path)?;
    let start = table_off as usize;
    let end = start
        .checked_add(count as usize * BLOCK_ENTRY_LEN)
        .ok_or_else(|| malformed(path, "block table size overflows"))?;
    if end > file.len() {
        return Err(malformed(path, "block table runs past end of file"));
    }
    Ok(blocks_from_table(&file[start..end], count))
}

/// Read the block table from a seekable KCAP file without reading it whole
/// (used for the multi-gigabyte `.archive`).
pub fn read_block_table_stream<R: Read + Seek>(
    reader: &mut R,
    path: &Path,
) -> Result<Vec<Block>> {
    let mut header = [0u8; HEADER_LEN];
    reader.seek(SeekFrom::Start(0)).map_err(|e| io(path, e))?;
    reader.read_exact(&mut header).map_err(|e| io(path, e))?;
    let (table_off, count) = parse_header(&header, path)?;

    let mut table = vec![0u8; count as usize * BLOCK_ENTRY_LEN];
    reader
        .seek(SeekFrom::Start(table_off))
        .map_err(|e| io(path, e))?;
    reader.read_exact(&mut table).map_err(|e| io(path, e))?;
    Ok(blocks_from_table(&table, count))
}

pub fn malformed(path: &Path, detail: impl Into<String>) -> VfsError {
    VfsError::Malformed {
        path: path.to_path_buf(),
        detail: detail.into(),
    }
}

pub fn io(path: &Path, source: std::io::Error) -> VfsError {
    VfsError::Io {
        path: path.to_path_buf(),
        source,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use std::path::PathBuf;

    /// Build a minimal valid KCAP file with the given block table placed at the
    /// end, and return the raw bytes.
    pub(crate) fn build_kcap(blocks: &[Block], payload_len: usize) -> Vec<u8> {
        let table_off = (HEADER_LEN + payload_len) as u64;
        let mut file = vec![0u8; HEADER_LEN + payload_len];
        file[0..4].copy_from_slice(MAGIC_KCAP);
        file[4..8].copy_from_slice(&1u32.to_le_bytes());
        file[BLOCK_TABLE_OFFSET_FIELD..BLOCK_TABLE_OFFSET_FIELD + 8]
            .copy_from_slice(&table_off.to_le_bytes());
        file[BLOCK_COUNT_FIELD..BLOCK_COUNT_FIELD + 4]
            .copy_from_slice(&(blocks.len() as u32).to_le_bytes());
        for b in blocks {
            file.extend_from_slice(&b.offset.to_le_bytes());
            file.extend_from_slice(&b.size.to_le_bytes());
        }
        file
    }

    #[test]
    fn parses_header_and_block_table() {
        let blocks = [
            Block { offset: 0, size: 0 },
            Block {
                offset: HEADER_LEN as u64,
                size: 4,
            },
        ];
        let file = build_kcap(&blocks, 4);
        let path = PathBuf::from("test.index");
        let parsed = read_block_table_bytes(&file, &path).unwrap();
        assert_eq!(parsed, blocks);

        let mut cur = Cursor::new(file);
        assert_eq!(read_block_table_stream(&mut cur, &path).unwrap(), blocks);
    }

    #[test]
    fn rejects_bad_signature() {
        let mut file = build_kcap(&[], 0);
        file[0] = b'X';
        let err = read_block_table_bytes(&file, &PathBuf::from("x")).unwrap_err();
        assert!(matches!(err, VfsError::BadSignature(_)));
    }

    #[test]
    fn rejects_bad_version() {
        let mut file = build_kcap(&[], 0);
        file[4..8].copy_from_slice(&2u32.to_le_bytes());
        let err = read_block_table_bytes(&file, &PathBuf::from("x")).unwrap_err();
        assert!(matches!(err, VfsError::BadVersion { version: 2, .. }));
    }
}
