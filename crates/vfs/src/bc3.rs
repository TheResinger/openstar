//! The DXT5 (BC3) blocks the client makes of the pictures it decodes from a `.tex`'s DCT codec
//! (`spec/rules/textures.md` §3).
//!
//! It encodes on the CPU as it decodes, for speed: a block's two colours are the corners of the box around its texels,
//! drawn in by a sixteenth of its size (`FUN_1402c7250`), its alpha has the eight steps between the drawn-in ends
//! (`FUN_1402c77d0`), and each texel takes the nearest of the four colours by the sum of the channels' differences
//! (`FUN_1402c74e0`). The blocks made here are the client's own, bit for bit: the test's vectors are what its functions
//! made of the same texels.

/// `a × b / 65536`, as `pmulhw` rounds it.
fn high(a: u32, b: u32) -> u32 {
    (a * b) >> 16
}

/// The BC3 blocks of `rgba`, a picture of `width` × `height` texels, both multiples of 4.
pub(crate) fn encode(rgba: &[u8], width: usize, height: usize) -> Vec<u8> {
    debug_assert!(width.is_multiple_of(4) && height.is_multiple_of(4) && rgba.len() == width * height * 4);
    let mut out = Vec::with_capacity(width * height);
    for by in (0..height).step_by(4) {
        for bx in (0..width).step_by(4) {
            let mut texels = [[0u8; 4]; 16];
            for (y, row) in texels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let at = ((by + y) * width + bx) * 4;
                row.as_flattened_mut().copy_from_slice(&rgba[at..at + 16]);
            }
            out.extend_from_slice(&block(&texels));
        }
    }
    out
}

fn block(texels: &[[u8; 4]; 16]) -> [u8; 16] {
    let (low, high) = ends(texels);
    let mut out = [0u8; 16];
    out[0] = high[3];
    out[1] = low[3];
    out[2..8].copy_from_slice(&alpha_codes(texels, low[3], high[3]).to_le_bytes()[..6]);
    out[8..10].copy_from_slice(&rgb565(high).to_le_bytes());
    out[10..12].copy_from_slice(&rgb565(low).to_le_bytes());
    out[12..16].copy_from_slice(&colour_codes(texels, low, high).to_le_bytes());
    out
}

fn rgb565([r, g, b, _]: [u8; 4]) -> u16 {
    (u16::from(r) >> 3) << 11 | (u16::from(g) >> 2) << 5 | u16::from(b) >> 3
}

/// The block's two ends: the least and the greatest of each channel, a sixteenth of their distance nearer each other. Red
/// and blue change ends where they fall as green rises.
fn ends(texels: &[[u8; 4]; 16]) -> ([u8; 4], [u8; 4]) {
    let (mut low, mut high) = ([255u8; 4], [0u8; 4]);
    for t in texels {
        for c in 0..4 {
            low[c] = low[c].min(t[c]);
            high[c] = high[c].max(t[c]);
        }
    }
    // Four times the texel less the middle, so that nothing is rounded.
    let off = |t: &[u8; 4], c: usize| 4 * i32::from(t[c]) - 2 * (i32::from(low[c]) + i32::from(high[c]));
    let against_green = |c: usize| texels.iter().map(|t| off(t, c) * off(t, 1)).sum::<i32>() < 0;
    let swapped = [against_green(0), false, against_green(2), false];
    for c in 0..4 {
        let inset = (high[c] - low[c]) >> 4;
        (low[c], high[c]) = (low[c] + inset, high[c] - inset);
        if swapped[c] {
            std::mem::swap(&mut low[c], &mut high[c]);
        }
    }
    (low, high)
}

/// Three bits for each texel: which of the eight steps from `high` (0) to `low` (1) its alpha is nearest.
fn alpha_codes(texels: &[[u8; 4]; 16], low: u8, high_end: u8) -> u64 {
    let (low, top) = (u32::from(low), u32::from(high_end));
    // Half a step over the ends' sevenths, as 4682 / 65536 and 9363 / 65536.
    let half = high(top - low, 4682);
    let limits: [u32; 7] = std::array::from_fn(|i| {
        let i = i as u32;
        if i == 0 { low + half } else { high(i * top + (7 - i) * low, 9363) + half }
    });
    let mut codes = 0;
    for (i, t) in texels.iter().enumerate() {
        let under = limits.iter().filter(|&&limit| u32::from(t[3]) <= limit).count() as u64;
        let step = (under + 1) & 7;
        codes |= (if step < 2 { step ^ 1 } else { step }) << (3 * i);
    }
    codes
}

/// Two bits for each texel: which of the block's four colours it is nearest.
fn colour_codes(texels: &[[u8; 4]; 16], low: [u8; 4], high_end: [u8; 4]) -> u32 {
    // The ends as the client takes them to come out of the block. It keeps six bits of the blue and five of the green
    // where the block keeps the reverse, so a texel between two colours can get the one next to its nearest.
    let kept = |[r, g, b, _]: [u8; 4]| {
        let (r, g, b) = (u32::from(r) & 0xF8, u32::from(g) & 0xF8, u32::from(b) & 0xFC);
        [r | r >> 5, g | g >> 5, b | b >> 6]
    };
    let (c0, c1) = (kept(high_end), kept(low));
    let third = |near: [u32; 3], far: [u32; 3]| std::array::from_fn(|c| high(2 * near[c] + far[c], 0x5556));
    let colours: [[u32; 3]; 4] = [c0, c1, third(c0, c1), third(c1, c0)];
    let mut codes = 0;
    for (i, t) in texels.iter().enumerate() {
        let d = colours.map(|colour| (0..3).map(|c| u32::from(t[c]).abs_diff(colour[c])).sum::<u32>());
        let inner = d[0] > d[2] && d[1] > d[2] || d[0] > d[3] && d[1] > d[3];
        let far = d[0] > d[3] && d[2] > d[3];
        // 0 and 1 are the ends, 2 and 3 what lies between them, 2 nearer to 0.
        codes |= (u32::from(inner) << 1 | u32::from(far)) << (2 * i);
    }
    codes
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bytes of a number in hex.
    fn bytes<const N: usize>(hex: &str) -> [u8; N] {
        std::array::from_fn(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap())
    }

    #[test]
    fn blocks_are_the_clients() {
        // Texels (RGBA), and the block the client's functions make of them: noise, and two gradients with some.
        for (texels, expected) in [
            (
                "e7eee7615ef35f30e49b482e15cae75007201e12617b0feda7e1647796ff022b\
                 ea8ed02a82a175930f2337cd3794c52208006d6b1af0c0cbd625658aac2c9faa",
                "e01ffe1d34a152719bdf6210acad98b1",
            ),
            (
                "0cd7384c0bcb3f3e11bf373821b52e3325af2d302b982c403089213143861933\
                 467f1728476f242b4d69192f5966193161550c206e460a2072450523842c0916",
                "4919d858916ef93b6716a17980aaff57",
            ),
            (
                "3b371a7e323b188d4643208a3f4b22924b622e90446338a0577a3a9d57754caa\
                 608d49b856855cb7638f54b36d9a65c167a465cb78b66cc676c074d773cc7add",
                "d883f97fbb2427010e76033255ffaa02",
            ),
        ] {
            let texels: [u8; 64] = bytes(texels);
            assert_eq!(encode(&texels, 4, 4), bytes::<16>(expected));
        }
    }

    #[test]
    fn blocks_go_row_by_row() {
        // 8 x 8 of four flat blocks.
        let texel = |x: usize, y: usize| [(x / 4 + 2 * (y / 4)) as u8 * 64; 4];
        let rgba: Vec<u8> = (0..64).flat_map(|i| texel(i % 8, i / 8)).collect();
        let blocks = encode(&rgba, 8, 8);
        let alphas: Vec<u8> = blocks.as_chunks::<16>().0.iter().map(|b| b[0]).collect();
        assert_eq!(alphas, [0, 64, 128, 192]);
    }
}
