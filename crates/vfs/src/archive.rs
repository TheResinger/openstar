//! One mounted `.index` + `.archive` pair.

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::compress::decompress;
use crate::kcap::{self, u32_le, Block, MAGIC_AARC, MAGIC_AIDX};
use crate::{Compression, Result, VfsError};

const DIR_RECORD_LEN: usize = 8;
const FILE_RECORD_LEN: usize = 56;
const AARC_ENTRY_LEN: usize = 32;
const SHA1_LEN: usize = 20;

/// A subdirectory entry in a directory block.
#[derive(Debug, Clone)]
pub struct DirEntry {
    pub name: String,
    /// Block index of this subdirectory's own directory block.
    pub block: u32,
}

/// A file's metadata, as stored in the index. The bytes live in the `.archive`
/// and are fetched with [`Archive::read`].
#[derive(Debug, Clone)]
pub struct FileEntry {
    pub name: String,
    pub compression: Compression,
    /// Windows `FILETIME` of the last write (0 if unknown).
    pub write_time: u64,
    pub uncompressed_size: u64,
    pub compressed_size: u64,
    /// SHA-1 of the file contents; the key into the archive's AARC table.
    pub hash: [u8; SHA1_LEN],
}

/// A mounted WildStar archive. Holds the whole `.index` in memory and keeps the
/// `.archive` open for random reads.
pub struct Archive {
    name: String,
    index_path: PathBuf,
    data_path: PathBuf,
    index: Vec<u8>,
    index_blocks: Vec<Block>,
    data_blocks: Vec<Block>,
    aarc: HashMap<[u8; SHA1_LEN], u32>,
    data: Mutex<File>,
    root_block: u32,
}

impl Archive {
    /// Open the archive described by `index_path`; its sibling `.archive` must
    /// exist next to it.
    pub fn open(index_path: impl AsRef<Path>) -> Result<Archive> {
        let index_path = index_path.as_ref().to_path_buf();
        let data_path = index_path.with_extension("archive");
        if !data_path.exists() {
            return Err(VfsError::MissingArchive(index_path));
        }

        let index = std::fs::read(&index_path).map_err(|e| kcap::io(&index_path, e))?;
        let index_blocks = kcap::read_block_table_bytes(&index, &index_path)?;
        let root_block = find_root_block(&index, &index_blocks, &index_path)?;

        let mut data = File::open(&data_path).map_err(|e| kcap::io(&data_path, e))?;
        let data_blocks = kcap::read_block_table_stream(&mut data, &data_path)?;
        let aarc = read_aarc_table(&mut data, &data_blocks, &data_path)?;

        let name = index_path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "(unnamed)".into());

        Ok(Archive {
            name,
            index_path,
            data_path,
            index,
            index_blocks,
            data_blocks,
            aarc,
            data: Mutex::new(data),
            root_block,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn index_path(&self) -> &Path {
        &self.index_path
    }

    pub fn data_path(&self) -> &Path {
        &self.data_path
    }

    /// Number of distinct content blocks in the archive (AARC entries).
    pub fn file_count(&self) -> usize {
        self.aarc.len()
    }

    /// Parse the contents of a directory, given its block index. The root is
    /// [`root_block`](Self::root_block).
    pub fn read_dir(&self, block_index: u32) -> (Vec<DirEntry>, Vec<FileEntry>) {
        parse_directory_block(&self.index, &self.index_blocks, block_index)
    }

    /// Block index of the root directory.
    pub fn root_block(&self) -> u32 {
        self.root_block
    }

    /// Resolve a `/`-separated (or `\`) path to a file record.
    pub fn find_file(&self, path: &str) -> Option<FileEntry> {
        let parts: Vec<&str> = path
            .split(['/', '\\'])
            .filter(|p| !p.is_empty())
            .collect();
        if parts.is_empty() {
            return None;
        }

        let mut block = self.root_block;
        for part in &parts[..parts.len() - 1] {
            let (dirs, _) = self.read_dir(block);
            let dir = dirs
                .into_iter()
                .find(|d| d.name.eq_ignore_ascii_case(part))?;
            block = dir.block;
        }

        let (_, files) = self.read_dir(block);
        let last = parts[parts.len() - 1];
        files.into_iter().find(|f| f.name.eq_ignore_ascii_case(last))
    }

    /// The files directly inside a `/`-separated (or `\`) directory path, matched
    /// case-insensitively. `None` if the directory does not exist; an empty
    /// path lists the root.
    pub fn list_dir(&self, path: &str) -> Option<Vec<FileEntry>> {
        let mut block = self.root_block;
        for part in path.split(['/', '\\']).filter(|p| !p.is_empty()) {
            let (dirs, _) = self.read_dir(block);
            block = dirs
                .into_iter()
                .find(|d| d.name.eq_ignore_ascii_case(part))?
                .block;
        }
        Some(self.read_dir(block).1)
    }

    /// Every file in the archive, paired with its full `/`-separated path.
    pub fn walk(&self) -> Vec<(String, FileEntry)> {
        let mut out = Vec::new();
        let mut stack = vec![(String::new(), self.root_block)];
        while let Some((prefix, block)) = stack.pop() {
            let (dirs, files) = self.read_dir(block);
            for f in files {
                let path = join_path(&prefix, &f.name);
                out.push((path, f));
            }
            for d in dirs {
                stack.push((join_path(&prefix, &d.name), d.block));
            }
        }
        out
    }

    /// Read and decompress a file's full contents.
    pub fn read(&self, file: &FileEntry) -> Result<Vec<u8>> {
        let raw = self.read_raw(file)?;
        decompress(&raw, file.compression, file.uncompressed_size, || {
            format!("{}://{}", self.name, file.name)
        })
    }

    /// Read and decompress at most `max_bytes` of a file (a cheap peek; the
    /// whole block is still read and decompressed, then truncated).
    pub fn read_prefix(&self, file: &FileEntry, max_bytes: usize) -> Result<Vec<u8>> {
        let mut bytes = self.read(file)?;
        bytes.truncate(max_bytes);
        Ok(bytes)
    }

    /// Read a file's raw (still-compressed) archive block.
    pub fn read_raw(&self, file: &FileEntry) -> Result<Vec<u8>> {
        let block_index = *self.aarc.get(&file.hash).ok_or_else(|| kcap::malformed(
            &self.data_path,
            format!("no AARC entry for {}", hex(&file.hash)),
        ))?;
        let block = self
            .data_blocks
            .get(block_index as usize)
            .ok_or_else(|| kcap::malformed(&self.data_path, "AARC points past the block table"))?;

        let size = usize::try_from(block.size)
            .map_err(|_| kcap::malformed(&self.data_path, "block larger than address space"))?;
        let mut raw = vec![0u8; size];
        {
            let mut data = self.data.lock().expect("archive data mutex poisoned");
            data.seek(SeekFrom::Start(block.offset))
                .map_err(|e| kcap::io(&self.data_path, e))?;
            data.read_exact(&mut raw)
                .map_err(|e| kcap::io(&self.data_path, e))?;
        }
        Ok(raw)
    }
}

fn find_root_block(index: &[u8], blocks: &[Block], path: &Path) -> Result<u32> {
    for block in blocks {
        if block.size < 16 {
            continue;
        }
        let (start, end) = (block.offset as usize, (block.offset + 16) as usize);
        if end > index.len() {
            continue;
        }
        let span = &index[start..end];
        if &span[0..4] == MAGIC_AIDX {
            return Ok(u32_le(span, 12));
        }
    }
    Err(kcap::malformed(path, "no AIDX block, so there is no directory tree"))
}

fn read_aarc_table(
    data: &mut File,
    blocks: &[Block],
    path: &Path,
) -> Result<HashMap<[u8; SHA1_LEN], u32>> {
    let mut probe = [0u8; 16];
    let mut found = None;
    for block in blocks {
        if block.size < 16 {
            continue;
        }
        data.seek(SeekFrom::Start(block.offset))
            .map_err(|e| kcap::io(path, e))?;
        data.read_exact(&mut probe).map_err(|e| kcap::io(path, e))?;
        if &probe[0..4] == MAGIC_AARC {
            found = Some((u32_le(&probe, 8), u32_le(&probe, 12)));
            break;
        }
    }

    let (entry_count, table_block) =
        found.ok_or_else(|| kcap::malformed(path, "no AARC table, so no file can be located"))?;

    let table = blocks
        .get(table_block as usize)
        .ok_or_else(|| kcap::malformed(path, "AARC table block index out of range"))?;

    let bytes_len = entry_count as usize * AARC_ENTRY_LEN;
    let mut buf = vec![0u8; bytes_len];
    data.seek(SeekFrom::Start(table.offset))
        .map_err(|e| kcap::io(path, e))?;
    data.read_exact(&mut buf).map_err(|e| kcap::io(path, e))?;

    let mut map = HashMap::with_capacity(entry_count as usize);
    for i in 0..entry_count as usize {
        let e = &buf[i * AARC_ENTRY_LEN..];
        let data_block = u32_le(e, 0);
        let mut hash = [0u8; SHA1_LEN];
        hash.copy_from_slice(&e[4..4 + SHA1_LEN]);
        map.insert(hash, data_block);
    }
    Ok(map)
}

/// Parse one directory block into its subdirectories and files. Returns empty
/// vectors (and logs) if the block index or block contents are malformed, so a
/// corrupt branch can't panic a whole walk.
pub(crate) fn parse_directory_block(
    index: &[u8],
    blocks: &[Block],
    block_index: u32,
) -> (Vec<DirEntry>, Vec<FileEntry>) {
    let empty = (Vec::new(), Vec::new());

    let Some(block) = blocks.get(block_index as usize) else {
        return empty;
    };
    let start = block.offset as usize;
    let end = match start.checked_add(block.size as usize) {
        Some(end) if block.size >= 8 && end <= index.len() => end,
        _ => {
            log::warn!("vfs: directory block {block_index} is out of bounds");
            return empty;
        }
    };
    let span = &index[start..end];

    let dir_count = u32_le(span, 0) as usize;
    let file_count = u32_le(span, 4) as usize;
    let record_bytes = dir_count * DIR_RECORD_LEN + file_count * FILE_RECORD_LEN;
    if 8 + record_bytes > span.len() {
        log::warn!("vfs: directory block {block_index} records overflow the block");
        return empty;
    }
    let names = &span[8 + record_bytes..];

    let mut dirs = Vec::with_capacity(dir_count);
    let mut cursor = 8;
    for _ in 0..dir_count {
        let name_offset = u32_le(span, cursor);
        let block = u32_le(span, cursor + 4);
        dirs.push(DirEntry {
            name: read_name(names, name_offset),
            block,
        });
        cursor += DIR_RECORD_LEN;
    }

    let mut files = Vec::with_capacity(file_count);
    for _ in 0..file_count {
        let r = &span[cursor..];
        let name_offset = u32_le(r, 0);
        let compression = Compression::from_u32(u32_le(r, 4));
        let write_time = kcap::u64_le(r, 8);
        let uncompressed_size = kcap::u64_le(r, 16);
        let compressed_size = kcap::u64_le(r, 24);
        let mut hash = [0u8; SHA1_LEN];
        hash.copy_from_slice(&r[32..32 + SHA1_LEN]);
        files.push(FileEntry {
            name: read_name(names, name_offset),
            compression,
            write_time,
            uncompressed_size,
            compressed_size,
            hash,
        });
        cursor += FILE_RECORD_LEN;
    }

    (dirs, files)
}

fn read_name(names: &[u8], offset: u32) -> String {
    let offset = offset as usize;
    if offset >= names.len() {
        return "(unnamed)".into();
    }
    let tail = &names[offset..];
    let end = tail.iter().position(|&b| b == 0).unwrap_or(tail.len());
    String::from_utf8_lossy(&tail[..end]).into_owned()
}

fn join_path(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        name.to_string()
    } else {
        format!("{prefix}/{name}")
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a directory block body: `[dir_count][file_count]` + records + name
    /// heap. Returns the block bytes.
    fn build_dir_block(dirs: &[(&str, u32)], files: &[(&str, Compression, u64)]) -> Vec<u8> {
        let mut names = Vec::new();
        let name_offset = |heap: &mut Vec<u8>, s: &str| -> u32 {
            let off = heap.len() as u32;
            heap.extend_from_slice(s.as_bytes());
            heap.push(0);
            off
        };

        // Reserve name offsets first so records can reference them.
        let dir_offsets: Vec<u32> = dirs.iter().map(|(n, _)| name_offset(&mut names, n)).collect();
        let file_offsets: Vec<u32> =
            files.iter().map(|(n, _, _)| name_offset(&mut names, n)).collect();

        let mut body = Vec::new();
        body.extend_from_slice(&(dirs.len() as u32).to_le_bytes());
        body.extend_from_slice(&(files.len() as u32).to_le_bytes());
        for (i, (_, block)) in dirs.iter().enumerate() {
            body.extend_from_slice(&dir_offsets[i].to_le_bytes());
            body.extend_from_slice(&block.to_le_bytes());
        }
        for (i, (_, comp, size)) in files.iter().enumerate() {
            body.extend_from_slice(&file_offsets[i].to_le_bytes()); // name
            let comp_val: u32 = match comp {
                Compression::Uncompressed => 1,
                Compression::ZLib => 3,
                Compression::Lzma => 5,
                Compression::Unknown(v) => *v,
            };
            body.extend_from_slice(&comp_val.to_le_bytes()); // compression
            body.extend_from_slice(&0u64.to_le_bytes()); // write time
            body.extend_from_slice(&size.to_le_bytes()); // uncompressed
            body.extend_from_slice(&size.to_le_bytes()); // compressed
            body.extend_from_slice(&[0u8; SHA1_LEN]); // hash
            body.extend_from_slice(&[0u8; 4]); // trailing/padding
        }
        body.extend_from_slice(&names);
        body
    }

    #[test]
    fn parses_directory_records_and_names() {
        let body = build_dir_block(
            &[("Art", 5), ("Text", 9)],
            &[("a.tbl", Compression::ZLib, 100), ("b.bin", Compression::Lzma, 200)],
        );
        // Lay the block out starting at offset 0 of a fake index buffer.
        let blocks = [Block {
            offset: 0,
            size: body.len() as u64,
        }];
        let (dirs, files) = parse_directory_block(&body, &blocks, 0);

        assert_eq!(dirs.len(), 2);
        assert_eq!(dirs[0].name, "Art");
        assert_eq!(dirs[0].block, 5);
        assert_eq!(dirs[1].name, "Text");

        assert_eq!(files.len(), 2);
        assert_eq!(files[0].name, "a.tbl");
        assert_eq!(files[0].compression, Compression::ZLib);
        assert_eq!(files[0].uncompressed_size, 100);
        assert_eq!(files[1].name, "b.bin");
        assert_eq!(files[1].compression, Compression::Lzma);
    }

    #[test]
    fn out_of_bounds_block_is_empty_not_a_panic() {
        let (dirs, files) = parse_directory_block(&[], &[], 7);
        assert!(dirs.is_empty() && files.is_empty());
    }
}
