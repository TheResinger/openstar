//! `.dds` images, which user addons may ship as textures, by the client's format table (`FUN_1402b5780`, `FUN_1402b56e0`,
//! the table at `0x140c40860`): BC1 to BC3 and the plain texels of up to 8 bits a channel. The first level of the first
//! picture is read, as the UI has no use for others.

use crate::tex::{self, Texture};
use crate::{Result, VfsError};

/// The magic and the header of 0x7C bytes.
const HEADER: usize = 0x80;
/// The header with the `DX10` one behind it.
const LONG_HEADER: usize = 0x94;
/// The longest side a texture can have in Direct3D 11.
const MAX_SIDE: usize = 16384;

const FOURCC: u32 = 0x4;
const RGB: u32 = 0x40;
const LUMINANCE: u32 = 0x2_0000;
const ALPHA: u32 = 0x2;

fn err(detail: &str) -> VfsError {
    VfsError::Decompress { what: "dds".into(), detail: detail.into() }
}

enum Format {
    /// Blocks, by their number in a `.tex` header.
    Blocks(u32),
    /// Texels of `bits` with a mask for each of red, green, blue and alpha.
    Masks { bits: usize, masks: [u32; 4] },
}

const RGBA8: Format = Format::Masks { bits: 32, masks: [0xFF, 0xFF00, 0xFF_0000, 0xFF00_0000] };

/// The picture in `bytes`.
///
/// **PROVISIONAL**: a grey picture comes out grey, where the client's texture has one channel (`R8_UNORM`), as in
/// [`crate::tga::decode`].
pub fn decode(bytes: &[u8]) -> Result<Texture> {
    let header = bytes.get(..HEADER).ok_or_else(|| err("shorter than a header"))?;
    let u32_at = |at: usize| u32::from_le_bytes([header[at], header[at + 1], header[at + 2], header[at + 3]]);
    if &header[..4] != b"DDS " || u32_at(4) != 0x7C || u32_at(0x4C) != 0x20 {
        return Err(err("has no header of the format"));
    }
    let (height, width) = (u32_at(0xC) as usize, u32_at(0x10) as usize);
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
        return Err(err("has a side of no size a texture can have"));
    }
    let mut data = &bytes[HEADER..];
    let format = if u32_at(0x50) & FOURCC != 0 && &header[0x54..0x58] == b"DX10" {
        let long = bytes.get(HEADER..LONG_HEADER).ok_or_else(|| err("shorter than its header"))?;
        data = &bytes[LONG_HEADER..];
        of_dxgi(u32::from_le_bytes([long[0], long[1], long[2], long[3]]))?
    } else {
        of_pixel_format(u32_at(0x50), &header[0x54..0x58], u32_at(0x58), std::array::from_fn(|i| u32_at(0x5C + i * 4)))?
    };
    let size = match format {
        Format::Blocks(number) => width.div_ceil(4) * height.div_ceil(4) * if number == 13 { 8 } else { 16 },
        Format::Masks { bits, .. } => width * height * bits / 8,
    };
    let data = data.get(..size).ok_or_else(|| err("ends too early"))?;
    let rgba = match format {
        Format::Blocks(number) => tex::decode_blocks(data, width, height, number),
        Format::Masks { bits, masks } => data
            .chunks_exact(bits / 8)
            .flat_map(|texel| {
                let v = texel.iter().rev().fold(0, |v, &b| v << 8 | u32::from(b));
                let [r, g, b, a] = masks.map(|mask| channel(v, mask));
                [r.unwrap_or(0), g.unwrap_or(0), b.unwrap_or(0), a.unwrap_or(255)]
            })
            .collect(),
    };
    Ok(Texture { width: width as u32, height: height as u32, rgba })
}

/// The part of `v` under `mask` on a scale of 0 to 255.
fn channel(v: u32, mask: u32) -> Option<u8> {
    let most = mask.checked_shr(mask.trailing_zeros())?;
    Some((((v & mask) >> mask.trailing_zeros()) * 255 / most) as u8)
}

fn of_pixel_format(flags: u32, four_cc: &[u8], bits: u32, masks: [u32; 4]) -> Result<Format> {
    if flags & FOURCC != 0 {
        // `DXT2` and `DXT4` are `DXT3` and `DXT5` with the alpha multiplied in, which the table only makes a note of.
        return match four_cc {
            b"DXT1" => Ok(Format::Blocks(13)),
            b"DXT2" | b"DXT3" => Ok(Format::Blocks(14)),
            b"DXT4" | b"DXT5" => Ok(Format::Blocks(15)),
            other => Err(err(&format!("is of the format {}", other.escape_ascii()))),
        };
    }
    let [r, g, b, a] = masks;
    let masks = match flags {
        f if f & RGB != 0 => [r, g, b, a],
        f if f & LUMINANCE != 0 => [r, r, r, a],
        f if f & ALPHA != 0 => [0, 0, 0, a],
        _ => return Err(err("is of texels with a palette or of an unknown kind")),
    };
    // The table's others have more bits a channel, which no picture of the UI needs.
    let narrow = |mask: &u32| *mask == 0 || mask >> mask.trailing_zeros() <= 0xFF && u64::from(*mask) >> bits.min(32) == 0;
    match bits {
        8 | 16 | 24 | 32 if masks.iter().all(narrow) => Ok(Format::Masks { bits: bits as usize, masks }),
        _ => Err(err(&format!("is of texels of {bits} bits with the masks {masks:X?}"))),
    }
}

/// The same formats by their `DXGI_FORMAT`, typeless and sRGB ones with them.
fn of_dxgi(format: u32) -> Result<Format> {
    let masks = |bits, masks| Ok(Format::Masks { bits, masks });
    match format {
        0x1B..=0x1D => Ok(RGBA8),
        0x57 | 0x5A | 0x5B => masks(32, [0xFF_0000, 0xFF00, 0xFF, 0xFF00_0000]),
        0x58 | 0x5C | 0x5D => masks(32, [0xFF_0000, 0xFF00, 0xFF, 0]),
        0x55 => masks(16, [0xF800, 0x7E0, 0x1F, 0]),
        0x56 => masks(16, [0x7C00, 0x3E0, 0x1F, 0x8000]),
        0x73 => masks(16, [0xF00, 0xF0, 0xF, 0xF000]),
        0x3D => masks(8, [0xFF, 0xFF, 0xFF, 0]),
        0x41 => masks(8, [0, 0, 0, 0xFF]),
        0x46..=0x48 => Ok(Format::Blocks(13)),
        0x49..=0x4B => Ok(Format::Blocks(14)),
        0x4C..=0x4E => Ok(Format::Blocks(15)),
        _ => Err(err(&format!("is of the DXGI format {format}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dds((width, height): (u32, u32), flags: u32, four_cc: &[u8; 4], bits: u32, masks: [u32; 4], data: &[u8]) -> Vec<u8> {
        let mut out = vec![0; HEADER];
        let mut put = |at: usize, v: &[u8; 4]| out[at..at + 4].copy_from_slice(v);
        put(0, b"DDS ");
        put(4, &0x7Cu32.to_le_bytes());
        put(0xC, &height.to_le_bytes());
        put(0x10, &width.to_le_bytes());
        put(0x4C, &0x20u32.to_le_bytes());
        put(0x50, &flags.to_le_bytes());
        put(0x54, four_cc);
        put(0x58, &bits.to_le_bytes());
        for (i, mask) in masks.iter().enumerate() {
            put(0x5C + i * 4, &mask.to_le_bytes());
        }
        out.extend_from_slice(data);
        out
    }

    fn texels(bytes: &[u8]) -> Vec<[u8; 4]> {
        decode(bytes).unwrap().rgba.as_chunks::<4>().0.to_vec()
    }

    #[test]
    fn plain_texels_go_by_their_masks() {
        let of = |flags, bits, masks, data: &[u8]| texels(&dds((1, 1), flags, &[0; 4], bits, masks, data));
        assert_eq!(of(0x41, 32, [0xFF_0000, 0xFF00, 0xFF, 0xFF00_0000], &[1, 2, 3, 4]), [[3, 2, 1, 4]]);
        assert_eq!(of(0x40, 32, [0xFF, 0xFF00, 0xFF_0000, 0], &[1, 2, 3, 4]), [[1, 2, 3, 255]]);
        assert_eq!(of(0x40, 24, [0xFF_0000, 0xFF00, 0xFF, 0], &[1, 2, 3]), [[3, 2, 1, 255]]);
        assert_eq!(of(0x40, 16, [0xF800, 0x7E0, 0x1F, 0], &0xF81Fu16.to_le_bytes()), [[255, 0, 255, 255]]);
        assert_eq!(of(0x41, 16, [0xF00, 0xF0, 0xF, 0xF000], &0x8F00u16.to_le_bytes()), [[255, 0, 0, 136]]);
        assert_eq!(of(0x2_0001, 16, [0xFF, 0, 0, 0xFF00], &[7, 9]), [[7, 7, 7, 9]]);
        assert_eq!(of(0x2, 8, [0, 0, 0, 0xFF], &[9]), [[0, 0, 0, 9]]);
    }

    #[test]
    fn blocks_are_unpacked() {
        // One block of the first colour, red.
        let red = [0x00, 0xF8, 0, 0, 0, 0, 0, 0];
        let file = dds((4, 4), 4, b"DXT1", 0, [0; 4], &red);
        assert_eq!(texels(&file), [[255, 0, 0, 255]; 16]);
        // A side that is no multiple of 4, and the smaller levels behind.
        let file = dds((3, 2), 4, b"DXT1", 0, [0; 4], &[red, red].concat());
        assert_eq!(texels(&file), [[255, 0, 0, 255]; 6]);
        // The same by its `DXGI_FORMAT`.
        let mut long = [0; 0x14];
        long[0] = 0x47;
        let file = dds((4, 4), 4, b"DX10", 0, [0; 4], &[&long[..], &red].concat());
        assert_eq!(texels(&file), [[255, 0, 0, 255]; 16]);
    }

    #[test]
    fn broken_files_are_refused() {
        let masks = [0xFF, 0xFF00, 0xFF_0000, 0];
        assert!(decode(b"DDS ").is_err());
        assert!(decode(&[0; HEADER + 4]).is_err(), "no magic");
        assert!(decode(&dds((1, 2), 0x40, &[0; 4], 32, masks, &[0; 7])).is_err(), "too short");
        assert!(decode(&dds((0, 1), 0x40, &[0; 4], 32, masks, &[])).is_err(), "no width");
        assert!(decode(&dds((1, 1), 0x20, &[0; 4], 8, [0; 4], &[0; 1025])).is_err(), "a palette");
        assert!(decode(&dds((1, 1), 0x40, &[0; 4], 32, [0x3FF, 0xF_FC00, 0x3FF0_0000, 0], &[0; 4])).is_err(), "10 bits");
        assert!(decode(&dds((1, 1), 0x2_0000, &[0; 4], 8, [0xFF00_0000; 4], &[0; 4])).is_err(), "a mask past the texel");
        assert!(decode(&dds((4, 4), 4, b"DX10", 0, [0; 4], &[0; 4])).is_err(), "half a header");
    }
}
