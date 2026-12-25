//! The game's movies: Bink 2 files (`.bk2`), a video with any number of audio tracks.
//!
//! The client plays them with `bink2w64.dll`; here the `bink2` crate decodes them (NOTICE.md). This module is all
//! that knows it: a [`Movie`] is opened from a file's bytes and gives its frames one after the other, each with the
//! sound that is stored with it. How and when they are shown is `spec/rules/movies.md`.

use bink2::container::split_frame;
use bink2::{AudioDecoder, Container, Decoder, DecoderOptions, Header};

/// The threads that decode a frame: as many as the client gives a movie (`FUN_140002870`), and as the files have
/// slices.
const THREADS: usize = 2;

/// The video flag of a file whose colours span the whole range of a byte (black is 0), which every movie of the
/// client has. The client tests the same bit of what the library says of an open file (`BINK +0x20`, `FUN_140002870`)
/// to pick the colour conversion.
const FULL_RANGE: u32 = 0x10;

#[derive(Debug, thiserror::Error)]
#[error("Bink 2: {0}")]
pub struct BinkError(String);

impl From<bink2::Error> for BinkError {
    fn from(e: bink2::Error) -> BinkError {
        BinkError(e.to_string())
    }
}

/// What a movie's header says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Info {
    /// The last letter of the file's signature (`KB2i`).
    pub revision: char,
    pub width: u32,
    pub height: u32,
    pub frames: u32,
    /// Frames a second, as a fraction.
    pub rate: (u32, u32),
    pub alpha: bool,
    /// Whether black is 0 and white 255 in the planes; else 16 and 235.
    pub full_range: bool,
    pub tracks: Vec<Track>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Track {
    /// What the client names a track by (`BinkSetSoundTrack`).
    pub id: u32,
    pub rate: u32,
    pub channels: u16,
}

/// A picture: a plane of luma, two of chroma at half the size each way, and maybe one of alpha, without padding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planes {
    pub width: u32,
    pub height: u32,
    pub y: Vec<u8>,
    pub cr: Vec<u8>,
    pub cb: Vec<u8>,
    pub alpha: Option<Vec<u8>>,
}

impl Planes {
    /// The size of the chroma planes.
    pub fn chroma_size(&self) -> (u32, u32) {
        (self.width.div_ceil(2), self.height.div_ceil(2))
    }
}

/// An open movie, at the frame [`Movie::next`] gives next.
pub struct Movie {
    bytes: Vec<u8>,
    /// Where the file starts in `bytes`.
    base: usize,
    header: Header,
    info: Info,
    video: Decoder,
    /// The tracks chosen, by their place in the file.
    audio: Vec<(usize, AudioDecoder)>,
    at: u32,
}

impl Movie {
    pub fn open(bytes: Vec<u8>) -> Result<Movie, BinkError> {
        let (base, header) = {
            let file = Container::parse(&bytes)?;
            (file.base_offset, file.header)
        };
        let track = |t: &bink2::AudioTrack| Track {
            id: t.id,
            rate: t.sample_rate.into(),
            channels: if t.is_stereo() { 2 } else { 1 },
        };
        let info = Info {
            revision: header.revision.into(),
            width: header.width,
            height: header.height,
            frames: header.num_frames,
            rate: (header.fps_num, header.fps_den),
            alpha: header.has_alpha(),
            full_range: header.video_flags & FULL_RANGE != 0,
            tracks: header.audio_tracks.iter().map(track).collect(),
        };
        let video = new_decoder(&header)?;
        Ok(Movie { bytes, base, header, info, video, audio: Vec::new(), at: 0 })
    }

    pub fn info(&self) -> &Info {
        &self.info
    }

    /// Decode these tracks along with the frames, by their IDs; those the file has not are left out. Returns the ones
    /// it has, in the order [`Movie::next`] gives their sound.
    pub fn choose_tracks(&mut self, ids: &[u32]) -> Result<Vec<Track>, BinkError> {
        self.audio.clear();
        let mut chosen = Vec::new();
        for id in ids {
            let Some(i) = self.info.tracks.iter().position(|t| t.id == *id) else { continue };
            self.audio.push((i, AudioDecoder::new(&self.header.audio_tracks[i], self.header.revision)?));
            chosen.push(self.info.tracks[i]);
        }
        Ok(chosen)
    }

    /// The next frame, `None` after the last one. `sound` gets the interleaved samples stored with it, for each of the
    /// chosen tracks; a file stores its sound ahead of its pictures.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self, mut sound: impl FnMut(usize, &[i16])) -> Option<Result<Planes, BinkError>> {
        let entry = self.header.frames.get(self.at as usize)?;
        self.at += 1;
        let start = self.base + entry.offset as usize;
        let Some(bytes) = self.bytes.get(start..start + entry.size as usize) else {
            return Some(Err(BinkError(format!("frame {} is not in the file", self.at))));
        };
        let packet = match split_frame(bytes, self.header.audio_tracks.len(), entry.keyframe) {
            Ok(packet) => packet,
            Err(e) => return Some(Err(e.into())),
        };
        let mut samples = Vec::new();
        for (n, (track, decoder)) in self.audio.iter_mut().enumerate() {
            samples.clear();
            // What was decoded before an error is played.
            if let Err(e) = decoder.decode(packet.audio[*track], &mut samples) {
                log::warn!("Bink audio, frame {}: {e}", self.at);
            }
            sound(n, &samples);
        }
        let frame = match self.video.decode(packet.video, packet.keyframe) {
            Ok(frame) => frame,
            Err(e) => return Some(Err(e.into())),
        };
        Some(Ok(Planes {
            width: frame.width as u32,
            height: frame.height as u32,
            y: frame.y,
            cr: frame.v,
            cb: frame.u,
            alpha: frame.alpha,
        }))
    }

    /// Go back to the first frame.
    pub fn rewind(&mut self) -> Result<(), BinkError> {
        self.at = 0;
        self.video = new_decoder(&self.header)?;
        self.audio.iter_mut().for_each(|(_, decoder)| decoder.reset());
        Ok(())
    }
}

fn new_decoder(header: &Header) -> Result<Decoder, BinkError> {
    let mut decoder = Decoder::new(header)?;
    decoder.set_options(DecoderOptions { threads: THREADS, ..DecoderOptions::default() });
    Ok(decoder)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file with a header, `tracks` audio tracks and `frames` frames whose packets are empty.
    fn file(frames: u32, tracks: &[u32]) -> Vec<u8> {
        let words = |v: &[u32]| v.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>();
        let mut f = b"KB2i".to_vec();
        f.extend(words(&[0, frames, 64, 0, 64, 32, 30, 1, FULL_RANGE, tracks.len() as u32, 0x0204_0100]));
        tracks.iter().for_each(|_| f.extend(words(&[4096])));
        // 48 kHz, stereo, 16 bits, DCT.
        tracks.iter().for_each(|_| f.extend(words(&[48_000 | 0x7000 << 16])));
        f.extend(words(tracks));
        // The index: the frames' offsets, the first a key frame, and the end.
        let start = f.len() as u32 + (frames + 1) * 4;
        let size = tracks.len() as u32 * 4;
        f.extend(words(&(0..=frames).map(|i| (start + i * size) | u32::from(i == 0)).collect::<Vec<_>>()));
        (0..frames).for_each(|_| f.extend(vec![0; size as usize]));
        let length = f.len() as u32 - 8;
        f[4..8].copy_from_slice(&length.to_le_bytes());
        f
    }

    #[test]
    fn a_header_is_read_and_tracks_are_chosen_by_id() {
        let mut movie = Movie::open(file(3, &[0, 2])).unwrap();
        let track = |id| Track { id, rate: 48_000, channels: 2 };
        assert_eq!(
            movie.info(),
            &Info {
                revision: 'i',
                width: 64,
                height: 32,
                frames: 3,
                rate: (30, 1),
                alpha: false,
                full_range: true,
                tracks: vec![track(0), track(2)],
            }
        );
        assert_eq!(movie.choose_tracks(&[2, 1]).unwrap(), [track(2)]);
        assert!(movie.choose_tracks(&[]).unwrap().is_empty());
    }

    #[test]
    fn a_bad_file_or_frame_is_an_error_and_the_end_is_none() {
        assert!(Movie::open(b"not a movie".to_vec()).is_err());
        let mut movie = Movie::open(file(1, &[0])).unwrap();
        // An empty video packet has no picture.
        assert!(movie.next(|_, _| {}).unwrap().is_err());
        assert!(movie.next(|_, _| {}).is_none());
        movie.rewind().unwrap();
        assert!(movie.next(|_, _| {}).is_some());
    }

    /// Decodes the start of a movie of the game, where there is one: `OPENSTAR_DATA_PATH=<Patch dir>`.
    #[test]
    fn a_movie_of_the_game_decodes() {
        let Some(dir) = std::env::var_os("OPENSTAR_DATA_PATH") else { return };
        let fs = crate::FileSystem::mount(dir).unwrap();
        let bytes = fs.read("ClientData://Art/Cinematics/Zones/Launch/Carbine_logo.bk2").unwrap();
        let mut movie = Movie::open(bytes).unwrap();
        assert_eq!((movie.info().width, movie.info().height, movie.info().frames), (1920, 1080, 89));
        assert_eq!(movie.choose_tracks(&[0]).unwrap().len(), 1);
        let mut samples = 0;
        let mut frames = 0;
        while let Some(frame) = movie.next(|_, s| samples += s.len() / 2) {
            let frame = frame.unwrap();
            assert_eq!((frame.y.len(), frame.cr.len(), frame.cb.len()), (1920 * 1080, 960 * 540, 960 * 540));
            frames += 1;
        }
        // About three seconds of both.
        assert_eq!(frames, 89);
        assert!((samples as f32 / 48_000.0 - 89.0 / 30.0).abs() < 0.2, "{samples} samples");
    }
}
