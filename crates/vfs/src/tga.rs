//! `.tga` images, which user addons ship as textures, read as the client reads them (`FUN_1402b5280`): true colour of 16,
//! 24 and 32 bits and 8-bit grey, plain or run-length encoded. No colour maps and no interleaving (`FUN_1402b45a0`).

use crate::tex::Texture;
use crate::{Result, VfsError};

const HEADER: usize = 0x12;
/// The longest side a texture can have in Direct3D 11.
const MAX_SIDE: usize = 16384;

fn err(detail: &str) -> VfsError {
    VfsError::Decompress { what: "tga".into(), detail: detail.into() }
}

/// The picture in `bytes`, its first row on top.
///
/// **PROVISIONAL**: a grey picture comes out grey, where the client's texture has one channel (`R8_UNORM`), as with the
/// L8 ones of [`crate::tex::levels`].
pub fn decode(bytes: &[u8]) -> Result<Texture> {
    let header = bytes.get(..HEADER).ok_or_else(|| err("shorter than a header"))?;
    let u16_at = |at: usize| usize::from(u16::from_le_bytes([header[at], header[at + 1]]));
    let (kind, depth, descriptor) = (header[2], header[0x10], header[0x11]);
    if header[1] != 0 || u16_at(5) != 0 || descriptor & 0xC0 != 0 {
        return Err(err("has a colour map or interleaved rows"));
    }
    let (width, height) = (u16_at(0xC), u16_at(0xE));
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
        return Err(err("has a side of no size a texture can have"));
    }
    let size = match (kind, depth) {
        (2 | 10, 16 | 24 | 32) | (3 | 11, 8) => usize::from(depth / 8),
        _ => return Err(err(&format!("is of type {kind} with {depth} bits"))),
    };
    let packed = kind & 8 != 0;
    let mut data = bytes.get(HEADER + usize::from(header[0])..).unwrap_or_default();
    // Asked before there is memory for the picture: a packet is 128 texels at most.
    let least = if packed { (width * height).div_ceil(128) * (1 + size) } else { width * height * size };
    if data.len() < least {
        return Err(err("ends too early"));
    }

    let mut rgba = vec![0; width * height * 4];
    let (from_right, from_top) = (descriptor & 0x10 != 0, descriptor & 0x20 != 0);
    let mut take = |n: usize| data.split_off(..n).ok_or_else(|| err("ends too early"));
    for row in 0..height {
        let y = if from_top { row } else { height - 1 - row };
        let out = &mut rgba[y * width * 4..][..width * 4];
        let mut x = 0;
        while x < width {
            // A packet does not go on in the next row.
            let (count, run) = match packed {
                true => take(1).map(|b| (usize::from(b[0] & 0x7F) + 1, b[0] & 0x80 != 0))?,
                false => (width, false),
            };
            if count > width - x {
                return Err(err("has a packet longer than its row"));
            }
            let texels = take(if run { size } else { count * size })?;
            for (i, texel) in texels.chunks_exact(size).cycle().take(count).enumerate() {
                let at = if from_right { width - 1 - x - i } else { x + i };
                out[at * 4..][..4].copy_from_slice(&rgba_of(texel));
            }
            x += count;
        }
    }
    // One without any alpha is opaque (`FUN_1402b4720`).
    if rgba.iter().skip(3).step_by(4).all(|&a| a == 0) {
        rgba.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
    }
    Ok(Texture { width: width as u32, height: height as u32, rgba })
}

fn rgba_of(texel: &[u8]) -> [u8; 4] {
    match *texel {
        [b, g, r, a] => [r, g, b, a],
        [b, g, r] => [r, g, b, 255],
        [low, high] => {
            let v = u16::from_le_bytes([low, high]);
            let channel = |shift: u16| ((u32::from(v >> shift & 31) * 255 + 15) / 31) as u8;
            [channel(10), channel(5), channel(0), if v & 0x8000 != 0 { 255 } else { 0 }]
        }
        [l] => [l, l, l, 255],
        _ => unreachable!("texels are of 1 to 4 bytes"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tga(kind: u8, (width, height): (u16, u16), depth: u8, descriptor: u8, data: &[u8]) -> Vec<u8> {
        let mut out = vec![0; HEADER];
        out[2] = kind;
        out[0xC..0xE].copy_from_slice(&width.to_le_bytes());
        out[0xE..0x10].copy_from_slice(&height.to_le_bytes());
        out[0x10] = depth;
        out[0x11] = descriptor;
        out.extend_from_slice(data);
        out
    }

    fn texels(bytes: &[u8]) -> Vec<[u8; 4]> {
        decode(bytes).unwrap().rgba.as_chunks::<4>().0.to_vec()
    }

    const RED: [u8; 4] = [255, 0, 0, 128];
    const GREEN: [u8; 4] = [0, 255, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 0];

    #[test]
    fn rows_and_columns_start_where_the_header_says() {
        // Red, green above; blue, blue below, in the file's BGRA.
        let data = [[0, 0, 255, 128], [0, 255, 0, 255], [255, 0, 0, 0], [255, 0, 0, 0]].concat();
        let of = |descriptor: u8| texels(&tga(2, (2, 2), 32, 8 | descriptor, &data));
        assert_eq!(of(0x20), [RED, GREEN, BLUE, BLUE]);
        assert_eq!(of(0), [BLUE, BLUE, RED, GREEN]);
        assert_eq!(of(0x30), [GREEN, RED, BLUE, BLUE]);
    }

    #[test]
    fn packets_are_unpacked() {
        // A run of two red, then one green as it is; the lower row a run of three blue.
        let mut data = vec![0x81, 0, 0, 255, 128, 0x00, 0, 255, 0, 255];
        data.extend([0x82, 255, 0, 0, 0]);
        let mut file = tga(10, (3, 2), 32, 0x28, &data);
        assert_eq!(texels(&file), [RED, RED, GREEN, BLUE, BLUE, BLUE]);
        // The same behind an image id.
        file[0] = 2;
        file.splice(HEADER..HEADER, [7, 7]);
        assert_eq!(texels(&file), [RED, RED, GREEN, BLUE, BLUE, BLUE]);
    }

    #[test]
    fn other_depths() {
        assert_eq!(texels(&tga(2, (1, 1), 24, 0, &[1, 2, 3])), [[3, 2, 1, 255]]);
        assert_eq!(texels(&tga(3, (1, 1), 8, 0, &[9])), [[9, 9, 9, 255]]);
        let sixteen = [0x7C00u16.to_le_bytes(), 0x801Fu16.to_le_bytes()].concat();
        assert_eq!(texels(&tga(2, (2, 1), 16, 0, &sixteen)), [[255, 0, 0, 0], [0, 0, 255, 255]]);
    }

    #[test]
    fn a_picture_without_alpha_is_opaque() {
        assert_eq!(texels(&tga(2, (2, 1), 32, 0, &[1, 2, 3, 0, 4, 5, 6, 0])), [[3, 2, 1, 255], [6, 5, 4, 255]]);
    }

    #[test]
    fn broken_files_are_refused() {
        assert!(decode(&[0; 17]).is_err());
        assert!(decode(&tga(2, (2, 1), 32, 0, &[0; 7])).is_err(), "too short");
        assert!(decode(&tga(10, (2, 1), 32, 0, &[0x82, 0, 0, 0, 0])).is_err(), "a run past its row");
        assert!(decode(&tga(10, (2, 1), 32, 0, &[0x01, 0, 0, 0, 0])).is_err(), "a packet cut short");
        assert!(decode(&tga(10, (16384, 16384), 32, 0, &[0x80, 0, 0, 0, 0])).is_err(), "far too short");
        assert!(decode(&tga(1, (1, 1), 8, 0, &[0])).is_err(), "a colour map");
        assert!(decode(&tga(2, (0, 1), 32, 0, &[])).is_err(), "no width");
    }
}
