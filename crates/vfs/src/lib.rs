//! Read-only virtual file system for WildStar's packed client data.
//!
//! WildStar ships its data as `.index` / `.archive` pairs in a container the
//! client calls **KCAP**. The `.index` holds the directory tree and per-file
//! metadata; the `.archive` holds the (usually compressed) file bytes, keyed by
//! the SHA-1 of their contents. See `docs/ARCHIVE_FORMAT.md` for the
//! on-disk layout this crate implements.
//!
//! # Example
//!
//! ```no_run
//! use openstar_vfs::FileSystem;
//!
//! // Mount every `.index`/`.archive` pair found under a dropped game folder.
//! let fs = FileSystem::mount("./Patch")?;
//! for w in fs.warnings() {
//!     eprintln!("vfs warning: {w}");
//! }
//!
//! // Read a file by its archive-qualified path.
//! if let Some((archive, file)) = fs.find("ClientData://Text/en-US.bin") {
//!     let bytes = archive.read(&file)?;
//!     println!("{} bytes", bytes.len());
//! }
//! # Ok::<(), openstar_vfs::VfsError>(())
//! ```

mod archive;
pub mod area;
mod bc3;
pub mod bink;
mod compress;
pub mod dds;
pub mod dgn;
pub mod i3;
mod kcap;
pub mod ltex;
pub mod m3;
pub mod picture;
pub mod sky;
pub mod tbl;
pub mod tex;
mod tex_dct;
pub mod tga;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub use archive::{Archive, DirEntry, FileEntry};
pub use kcap::Block;
pub use tex::Texture;

/// How a file's bytes are stored in the `.archive`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compression {
    /// Stored verbatim.
    Uncompressed,
    /// zlib-wrapped DEFLATE.
    ZLib,
    /// Raw LZMA1: 5-byte properties then the stream, with no size prefix (the
    /// uncompressed size comes from the index record).
    Lzma,
    /// A value the format didn't define; the raw bytes are returned as-is.
    Unknown(u32),
}

impl Compression {
    pub fn from_u32(value: u32) -> Self {
        match value {
            1 => Compression::Uncompressed,
            3 => Compression::ZLib,
            5 => Compression::Lzma,
            other => Compression::Unknown(other),
        }
    }
}

/// Errors produced while reading archives.
#[derive(Debug, thiserror::Error)]
pub enum VfsError {
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("{0}: not a KCAP container (bad signature)")]
    BadSignature(PathBuf),

    #[error("{path}: unsupported KCAP version {version}")]
    BadVersion { path: PathBuf, version: u32 },

    #[error("{path}: {detail}")]
    Malformed { path: PathBuf, detail: String },

    #[error("{0} has no sibling .archive")]
    MissingArchive(PathBuf),

    #[error("decompression failed for {what}: {detail}")]
    Decompress { what: String, detail: String },
}

type Result<T> = std::result::Result<T, VfsError>;

/// A set of mounted archives, addressed by name (`ClientData://path/to/file`).
pub struct FileSystem {
    root: PathBuf,
    archives: Vec<Archive>,
    by_name: HashMap<String, usize>,
    warnings: Vec<String>,
}

impl FileSystem {
    /// Mount every `*.index` under `dir` (recursively) that has a sibling
    /// `.archive`. Archives that fail to open are skipped and recorded in
    /// [`warnings`](Self::warnings) rather than aborting the whole mount.
    pub fn mount(dir: impl AsRef<Path>) -> Result<FileSystem> {
        let root = dir.as_ref().to_path_buf();
        let mut archives: Vec<Archive> = Vec::new();
        let mut by_name = HashMap::new();
        let mut warnings = Vec::new();

        let mut index_paths = Vec::new();
        collect_index_files(&root, &mut index_paths, &mut warnings);
        index_paths.sort();

        for index_path in index_paths {
            match Archive::open(&index_path) {
                Ok(archive) => {
                    let name = archive.name().to_string();
                    if let Some(prev) = by_name.insert(name.clone(), archives.len()) {
                        warnings.push(format!(
                            "duplicate archive name {name:?}: {} shadows {}",
                            index_path.display(),
                            archives[prev].index_path().display(),
                        ));
                    }
                    archives.push(archive);
                }
                Err(err) => warnings.push(err.to_string()),
            }
        }

        Ok(FileSystem {
            root,
            archives,
            by_name,
            warnings,
        })
    }

    /// The directory this file system was mounted from.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Non-fatal problems encountered while mounting.
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    /// The mounted archives, sorted by name.
    pub fn archives(&self) -> &[Archive] {
        &self.archives
    }

    /// Look up an archive by its name (e.g. `"ClientData"`).
    pub fn archive(&self, name: &str) -> Option<&Archive> {
        self.by_name.get(name).map(|&i| &self.archives[i])
    }

    /// Resolve an archive-qualified path (`"ClientData://Art/foo.tex"`) to its
    /// archive and file record.
    pub fn find(&self, qualified: &str) -> Option<(&Archive, FileEntry)> {
        let (name, inner) = split_qualified(qualified)?;
        let archive = self.archive(name)?;
        let file = archive.find_file(inner)?;
        Some((archive, file))
    }

    /// Read an archive-qualified path in one call.
    pub fn read(&self, qualified: &str) -> Result<Vec<u8>> {
        let (archive, file) = self.find(qualified).ok_or_else(|| VfsError::Malformed {
            path: PathBuf::from(qualified),
            detail: "no such file in any mounted archive".into(),
        })?;
        archive.read(&file)
    }
}

/// Split `"Name://inner/path"` into `("Name", "inner/path")`.
pub fn split_qualified(qualified: &str) -> Option<(&str, &str)> {
    let sep = qualified.find("://")?;
    if sep == 0 {
        return None;
    }
    Some((&qualified[..sep], &qualified[sep + 3..]))
}

fn collect_index_files(dir: &Path, out: &mut Vec<PathBuf>, warnings: &mut Vec<String>) {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) => {
            warnings.push(format!("{}: {err}", dir.display()));
            return;
        }
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
        if is_dir {
            collect_index_files(&path, out, warnings);
        } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("index"))
            && path.with_extension("archive").exists()
        {
            out.push(path);
        }
    }
}
