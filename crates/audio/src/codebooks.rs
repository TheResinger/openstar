//! The Vorbis codebook library. The media name their codebooks by number in a library the client's executable holds
//! (599 pointers at `0x140c19230`, read by `FUN_1408edcc0`), so decoding needs the user's own `WildStar64.exe`. It is
//! read at run time and not kept in this repository.

use std::path::{Path, PathBuf};

use crate::{malformed, Result};

/// The codebooks in the client's library.
const COUNT: usize = 599;
/// The most bytes of a codebook the client reads (`FUN_1408edcc0` sets up its bit reader with it).
const MAX_SIZE: usize = 0x36a;

pub struct Codebooks {
    /// Each book's packed bytes, and what follows up to [`MAX_SIZE`]: where one ends only its contents tell.
    books: Vec<Vec<u8>>,
}

struct Section {
    name: [u8; 8],
    address: u64,
    data: std::ops::Range<usize>,
}

impl Codebooks {
    /// A codebook's packed bytes.
    pub fn get(&self, index: u32) -> Option<&[u8]> {
        self.books.get(index as usize).map(Vec::as_slice)
    }

    pub fn from_books(books: Vec<Vec<u8>>) -> Self {
        Codebooks { books }
    }

    /// Find the library in the client's executable: the one run of [`COUNT`] ascending pointers in `.data`, each at
    /// most [`MAX_SIZE`] past the last. Looked for, rather than read at its address, so it does not hang on one build.
    pub fn from_exe(exe: &[u8]) -> Result<Self> {
        let sections = sections(exe).ok_or_else(|| malformed("not a 64-bit Windows executable"))?;
        let locate = |address: u64| {
            sections.iter().find_map(|s| {
                let at = s.data.start.checked_add(usize::try_from(address.checked_sub(s.address)?).ok()?)?;
                s.data.contains(&at).then_some((at, s.data.end))
            })
        };
        let data = sections
            .iter()
            .find(|s| &s.name == b".data\0\0\0")
            .ok_or_else(|| malformed("the executable has no .data section"))?;
        let pointers: Vec<u64> = exe[data.data.clone()]
            .as_chunks::<8>()
            .0
            .iter()
            .map(|b| u64::from_le_bytes(*b))
            .collect();
        let mut start = 0;
        for end in 1..=pointers.len() {
            let goes_on = end < pointers.len()
                && pointers[end].checked_sub(pointers[end - 1]).is_some_and(|d| d > 0 && d <= MAX_SIZE as u64);
            if goes_on {
                continue;
            }
            if end - start == COUNT {
                let books: Option<Vec<Vec<u8>>> = pointers[start..end]
                    .iter()
                    .map(|p| locate(*p).map(|(at, limit)| exe[at..limit.min(at + MAX_SIZE)].to_vec()))
                    .collect();
                if let Some(books) = books {
                    return Ok(Codebooks { books });
                }
            }
            start = end;
        }
        Err(malformed("the executable has no codebook library"))
    }

    /// Where the client's executable is for game data in `data_dir`: `OPENSTAR_CLIENT_EXE`, else `Client64` next to
    /// that folder (an install), else `Client64` in the working directory.
    pub fn find_exe(data_dir: &Path) -> Option<PathBuf> {
        if let Some(path) = std::env::var_os("OPENSTAR_CLIENT_EXE") {
            return Some(path.into());
        }
        let exe = Path::new("Client64").join("WildStar64.exe");
        let beside = data_dir.parent().map(|d| d.join(&exe));
        beside.into_iter().chain([exe]).find(|p| p.is_file())
    }
}

fn sections(exe: &[u8]) -> Option<Vec<Section>> {
    let u16_at = |at: usize| Some(u16::from_le_bytes(exe.get(at..at + 2)?.try_into().ok()?));
    let u32_at = |at: usize| Some(u32::from_le_bytes(exe.get(at..at + 4)?.try_into().ok()?));
    let pe = u32_at(0x3c)? as usize;
    if exe.get(pe..pe + 4)? != b"PE\0\0" || u16_at(pe + 24)? != 0x20b {
        return None;
    }
    let base = u64::from_le_bytes(exe.get(pe + 48..pe + 56)?.try_into().ok()?);
    let headers = pe + 24 + usize::from(u16_at(pe + 20)?);
    (0..usize::from(u16_at(pe + 6)?))
        .map(|i| {
            let h = headers + i * 40;
            let (size, at) = (u32_at(h + 16)? as usize, u32_at(h + 20)? as usize);
            let data = at..at.checked_add(size)?;
            exe.get(data.clone())?;
            Some(Section { name: exe.get(h..h + 8)?.try_into().ok()?, address: base + u64::from(u32_at(h + 12)?), data })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal executable: `.rdata` with the books, `.data` with the pointers after some other words.
    fn exe(count: usize) -> Vec<u8> {
        let base = 0x1_4000_0000u64;
        let mut e = vec![0u8; 0x400];
        e[0x3c] = 0x40;
        e[0x40..0x44].copy_from_slice(b"PE\0\0");
        e[0x46] = 2; // sections
        e[0x54] = 0xf0; // optional header size
        e[0x58..0x5a].copy_from_slice(&0x20bu16.to_le_bytes());
        e[0x70..0x78].copy_from_slice(&base.to_le_bytes());
        let books: Vec<u8> = (0..count).flat_map(|i| [i as u8; 4]).collect();
        let mut data = vec![0u8; 16];
        data.extend((0..count).flat_map(|i| (base + 0x1000 + i as u64 * 4).to_le_bytes()));
        data.extend([0u8; 8]);
        let mut at = 0x400u32;
        for (i, (name, address, bytes)) in [(b".rdata\0\0", 0x1000u32, &books), (b".data\0\0\0", 0x9000, &data)].iter().enumerate() {
            let h = 0x58 + 0xf0 + i * 40;
            e[h..h + 8].copy_from_slice(*name);
            e[h + 12..h + 16].copy_from_slice(&address.to_le_bytes());
            e[h + 16..h + 20].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
            e[h + 20..h + 24].copy_from_slice(&at.to_le_bytes());
            at += bytes.len() as u32;
        }
        e.extend(books);
        e.extend(data);
        e
    }

    #[test]
    fn finds_the_library_by_its_pointer_table() {
        let books = Codebooks::from_exe(&exe(COUNT)).unwrap();
        assert_eq!(&books.get(7).unwrap()[..5], [7, 7, 7, 7, 8]);
        assert_eq!(books.get(598).unwrap().len(), 4); // up to the section's end
        assert!(books.get(599).is_none());
    }

    #[test]
    fn rejects_other_files() {
        assert!(Codebooks::from_exe(&exe(COUNT - 1)).is_err());
        assert!(Codebooks::from_exe(b"MZ").is_err());
    }
}
