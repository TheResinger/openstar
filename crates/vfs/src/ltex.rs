//! Reader for the localised text file (`ClientDataEN://en-US.bin`, signature
//! **LTEX**, stored as the bytes `XETL`).
//!
//! Layout (verified against the shipped `en-US.bin`: version 4, LCID 1033,
//! 539 251 entries, which matches the record count of `DB/LocalizedText.tbl`):
//!
//! | Offset | Type | Field |
//! |---|---|---|
//! | 0x00 | `u32` | signature `XETL` |
//! | 0x04 | `u32` | version (4) |
//! | 0x08 | `u32` | language (1) |
//! | 0x0c | `u32` | Windows LCID (1033 = en-US) |
//! | 0x10 | `u64` × 2 | tag name: length (chars), offset |
//! | 0x20 | `u64` × 2 | short name: length, offset |
//! | 0x30 | `u64` × 2 | long name: length, offset |
//! | 0x40 | `u64` × 2 | entry count, entry offset |
//! | 0x50 | `u64` × 2 | text length (UTF-16 units), text offset |
//!
//! Offsets are relative to the end of the 0x60-byte header. Each entry is
//! `{u32 id; u32 text offset}`, the offset counted in UTF-16 units into the
//! text block; strings are NUL-terminated UTF-16LE. Ids are `LocalizedText`
//! ids; the UI's string keys (`"CRB_Login"`) map to them through
//! `DB/LocalizedEnum.tbl` (`enumName` → `localizedTextId`).

use std::collections::HashMap;

#[derive(Debug, thiserror::Error)]
pub enum LtexError {
    #[error("not a language file (bad signature)")]
    BadSignature,
    #[error("language file truncated: {0}")]
    Truncated(&'static str),
}

const SIGNATURE: &[u8; 4] = b"XETL";
const HEADER_SIZE: usize = 0x60;

/// A parsed language file: `LocalizedText` id → string.
pub struct LanguageFile {
    pub version: u32,
    pub lcid: u32,
    pub tag: String,
    pub short_name: String,
    pub long_name: String,
    offsets: HashMap<u32, u32>,
    text: Vec<u16>,
}

impl LanguageFile {
    pub fn parse(data: &[u8]) -> Result<Self, LtexError> {
        if data.len() < HEADER_SIZE {
            return Err(LtexError::Truncated("header"));
        }
        if &data[..4] != SIGNATURE {
            return Err(LtexError::BadSignature);
        }
        let u32_at = |o: usize| u32::from_le_bytes(data[o..o + 4].try_into().unwrap());
        let u64_at = |o: usize| u64::from_le_bytes(data[o..o + 8].try_into().unwrap()) as usize;
        let body = &data[HEADER_SIZE..];

        let (text_len, text_off) = (u64_at(0x50), u64_at(0x58));
        let text_bytes = body
            .get(text_off..text_off + text_len * 2)
            .ok_or(LtexError::Truncated("text block"))?;
        let text: Vec<u16> = text_bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();

        let (count, entry_off) = (u64_at(0x40), u64_at(0x48));
        let entries = body
            .get(entry_off..entry_off + count * 8)
            .ok_or(LtexError::Truncated("entries"))?;
        let offsets = entries
            .as_chunks::<8>()
            .0
            .iter()
            .map(|e| {
                (
                    u32::from_le_bytes(e[..4].try_into().unwrap()),
                    u32::from_le_bytes(e[4..].try_into().unwrap()),
                )
            })
            .collect();

        let name = |len_at: usize| -> String {
            let (len, off) = (u64_at(len_at), u64_at(len_at + 8));
            body.get(off..off + len * 2)
                .map(utf16_bytes_to_string)
                .unwrap_or_default()
                .trim_end_matches('\0')
                .to_owned()
        };
        Ok(Self {
            version: u32_at(0x04),
            lcid: u32_at(0x0c),
            tag: name(0x10),
            short_name: name(0x20),
            long_name: name(0x30),
            offsets,
            text,
        })
    }

    pub fn len(&self) -> usize {
        self.offsets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.offsets.is_empty()
    }

    /// The string with `LocalizedText` id `id`.
    pub fn get(&self, id: u32) -> Option<String> {
        let start = *self.offsets.get(&id)? as usize;
        let rest = self.text.get(start..)?;
        let end = rest.iter().position(|&c| c == 0).unwrap_or(rest.len());
        Some(String::from_utf16_lossy(&rest[..end]))
    }
}

fn utf16_bytes_to_string(b: &[u8]) -> String {
    let units: Vec<u16> = b
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect();
    String::from_utf16_lossy(&units)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a file in the shipped layout with the given (id, text) entries.
    fn build(entries: &[(u32, &str)]) -> Vec<u8> {
        let mut text: Vec<u16> = Vec::new();
        let mut table = Vec::new();
        for (id, s) in entries {
            table.push((*id, text.len() as u32));
            text.extend(s.encode_utf16());
            text.push(0);
        }
        let tag: Vec<u16> = "en-US\0".encode_utf16().collect();
        let mut body = Vec::new();
        let tag_off = body.len();
        body.extend(tag.iter().flat_map(|c| c.to_le_bytes()));
        let entry_off = body.len();
        for (id, off) in &table {
            body.extend(id.to_le_bytes());
            body.extend(off.to_le_bytes());
        }
        let text_off = body.len();
        body.extend(text.iter().flat_map(|c| c.to_le_bytes()));

        let mut out = Vec::new();
        out.extend(b"XETL");
        for v in [4u32, 1, 1033] {
            out.extend(v.to_le_bytes());
        }
        for v in [
            tag.len(),
            tag_off,
            0,
            0,
            0,
            0,
            table.len(),
            entry_off,
            text.len(),
            text_off,
        ] {
            out.extend((v as u64).to_le_bytes());
        }
        out.extend(body);
        out
    }

    #[test]
    fn round_trip() {
        let bytes = build(&[(134613, "Log In"), (583295, "Remember Email Address"), (7, "")]);
        let f = LanguageFile::parse(&bytes).unwrap();
        assert_eq!(f.len(), 3);
        assert_eq!(f.lcid, 1033);
        assert_eq!(f.tag, "en-US");
        assert_eq!(f.get(134613).as_deref(), Some("Log In"));
        assert_eq!(f.get(583295).as_deref(), Some("Remember Email Address"));
        assert_eq!(f.get(7).as_deref(), Some(""));
        assert_eq!(f.get(8), None);
    }

    #[test]
    fn rejects_bad_signature() {
        let mut bytes = build(&[(1, "x")]);
        bytes[0] = b'Z';
        assert!(matches!(LanguageFile::parse(&bytes), Err(LtexError::BadSignature)));
        assert!(LanguageFile::parse(&bytes[..10]).is_err());
    }
}
