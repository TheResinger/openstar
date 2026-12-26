//! The client's audio: its Wwise sound banks (`.bnk`, version 88) and media (`.wem`) read from the archives,
//! decoded, mixed and played. `spec/rules/audio.md` has the formats and where each was read from.
//!
//! - [`files`]: where banks and media come from (the mounted archives).
//! - [`wem`], [`adpcm`], [`vorbis`], [`codebooks`], [`decoder`]: one media file to samples.
//! - [`bank`], [`hirc`]: a bank's chunks and the objects that say what an event plays.
//! - [`engine`] (with `voice`, `place`, `music`, `limits`, `buses`, `effects` and `filter`): posts events and mixes what they start. No I/O, so it is tested (and rendered to files) offline.
//! - [`stream`]: samples of others, the movies', mixed in with it.
//! - [`system`], [`output`]: the threads around the engine, and the sound device.

pub mod adpcm;
pub mod bank;
pub mod bits;
mod buses;
pub mod codebooks;
pub mod decoder;
mod effects;
pub mod engine;
pub mod files;
mod filter;
pub mod hirc;
mod limits;
mod music;
mod output;
mod place;
pub mod stream;
pub mod system;
pub mod vorbis;
mod voice;
pub mod wem;

pub use codebooks::Codebooks;
pub use engine::{Engine, Handle};
pub use files::{AudioFiles, VfsAudioFiles};
pub use place::{Listener, Place};
pub use stream::Stream;
pub use system::{AudioSystem, StreamOpener, AHEAD_MS};

/// Why a bank, a media file or the codebook library could not be used.
#[derive(Debug, thiserror::Error)]
pub enum AudioError {
    #[error("{0}")]
    Malformed(String),
    #[error("codec {0:#06x} is not supported")]
    UnsupportedCodec(u16),
    #[error("Vorbis needs the codebooks of the client's executable (WildStar64.exe)")]
    NoCodebooks,
}

pub type Result<T> = std::result::Result<T, AudioError>;

pub(crate) fn malformed(what: impl Into<String>) -> AudioError {
    AudioError::Malformed(what.into())
}

/// The ID a name has in the banks: 32-bit FNV-1 over its lowercase bytes. Every `SoundEvent.tbl` row's `hash` is its
/// `name` hashed this way, and a bank's ID its file name's.
pub fn hash_name(name: &str) -> u32 {
    name.bytes().fold(0x811c_9dc5, |h: u32, b| h.wrapping_mul(0x0100_0193) ^ u32::from(b.to_ascii_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_hash_as_in_the_tables() {
        // SoundEvent.tbl row 111, and Init.bnk's BKHD.
        assert_eq!(hash_name("Stop_All_Delayed_Soft"), 569_583_137);
        assert_eq!(hash_name("Init"), 1_355_168_291);
    }
}
