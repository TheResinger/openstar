//! Where banks and media come from.

use std::collections::HashMap;
use std::sync::Arc;

use openstar_vfs::{FileEntry, FileSystem};

use crate::hash_name;

/// The sound files by ID.
pub trait AudioFiles: Send + Sync {
    /// The bank whose name hashes to `id`.
    fn bank(&self, id: u32) -> Option<Vec<u8>>;
    /// The loose media file `id` (`<id>.wem`).
    fn media(&self, id: u32) -> Option<Vec<u8>>;
}

/// The folders holding sounds, as (archive, folder): the shared ones and the English voices.
/// **PROVISIONAL**: the other languages' archives have folders of their own; we only look for the English one.
const FOLDERS: [(&str, &str); 2] = [("ClientData", "Audio"), ("ClientDataEN", "Audio/English(US)")];

type Files = HashMap<u32, (&'static str, FileEntry)>;

/// The sound files in the mounted archives. The client asks for `<id>.bnk` and `<id>.wem` by number
/// (`FUN_14034b030`); the archives name the banks, so those are found by their names' hashes.
pub struct VfsAudioFiles {
    fs: Arc<FileSystem>,
    banks: Files,
    media: Files,
}

impl VfsAudioFiles {
    pub fn new(fs: Arc<FileSystem>) -> Self {
        let (mut banks, mut media) = (Files::new(), Files::new());
        for (archive, folder) in FOLDERS {
            for file in fs.archive(archive).and_then(|a| a.list_dir(folder)).unwrap_or_default() {
                let Some((stem, extension)) = file.name.rsplit_once('.') else { continue };
                if extension.eq_ignore_ascii_case("bnk") {
                    banks.insert(hash_name(stem), (archive, file));
                } else if extension.eq_ignore_ascii_case("wem") {
                    if let Ok(id) = stem.parse() {
                        media.insert(id, (archive, file));
                    }
                }
            }
        }
        VfsAudioFiles { fs, banks, media }
    }

    /// The banks there are, in no order.
    pub fn bank_ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.banks.keys().copied()
    }

    /// The loose media there are, in no order.
    pub fn media_ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.media.keys().copied()
    }

    fn read(&self, files: &Files, id: u32) -> Option<Vec<u8>> {
        let (archive, file) = files.get(&id)?;
        match self.fs.archive(archive)?.read(file) {
            Ok(bytes) => Some(bytes),
            Err(e) => {
                log::warn!("{archive}: {}: {e}", file.name);
                None
            }
        }
    }
}

impl AudioFiles for VfsAudioFiles {
    fn bank(&self, id: u32) -> Option<Vec<u8>> {
        self.read(&self.banks, id)
    }

    fn media(&self, id: u32) -> Option<Vec<u8>> {
        self.read(&self.media, id)
    }
}
