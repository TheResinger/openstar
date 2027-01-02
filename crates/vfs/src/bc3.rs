//! The DXT5 (BC3) blocks the client makes of the pictures it decodes from a `.tex`'s DCT codec
//! (`spec/rules/textures.md` §3).
//!
//! It encodes on the CPU as it decodes, for speed: a block's two colours are the corners of the box around its texels,
//! drawn in by a sixteenth of its size (`FUN_1402c7250`), its alpha has the eight steps between the drawn-in ends
//! (`FUN_1402c77d0`), and each texel takes the nearest of the four colours by the sum of the channels' differences
//! (`FUN_1402c74e0`). The blocks made here are the client's own, bit for bit: the test's vectors are what its functions
//! made of the same texels. Like the client's it works on a block's 16 texels at once with SSE2, which every x86-64 has: a
//! world has a hundred million blocks. Any other processor has [`portable`].

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

#[cfg(any(not(target_arch = "x86_64"), test))]
mod portable;
#[cfg(not(target_arch = "x86_64"))]
pub(crate) use portable::encode;

/// The BC3 blocks of `rgba`, a picture of `width` × `height` texels, both multiples of 4.
#[cfg(target_arch = "x86_64")]
pub(crate) fn encode(rgba: &[u8], width: usize, height: usize) -> Vec<u8> {
    debug_assert!(width.is_multiple_of(4) && height.is_multiple_of(4) && rgba.len() == width * height * 4);
    let mut out = Vec::with_capacity(width * height);
    for rows in rgba.chunks_exact(width * 16) {
        for x in (0..width * 4).step_by(16) {
            let texels = std::array::from_fn(|y| {
                let row: &[u8; 16] = rows[y * width * 4 + x..][..16].try_into().unwrap();
                // SAFETY: the 16 bytes of `row`, wherever they lie. Every x86-64 has SSE2.
                unsafe { _mm_loadu_si128(row.as_ptr().cast()) }
            });
            // SAFETY: as above.
            out.extend_from_slice(&unsafe { block(&texels) });
        }
    }
    out
}

/// A block's rows, four RGBA texels each.
#[cfg(target_arch = "x86_64")]
type Rows = [__m128i; 4];

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
fn block(texels: &Rows) -> [u8; 16] {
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
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
fn ends(texels: &Rows) -> ([u8; 4], [u8; 4]) {
    let [a, b, c, d] = *texels;
    let least = _mm_min_epu8(_mm_min_epu8(a, b), _mm_min_epu8(c, d));
    let most = _mm_max_epu8(_mm_max_epu8(a, b), _mm_max_epu8(c, d));
    let least = _mm_min_epu8(least, _mm_shuffle_epi32::<0xEE>(least));
    let most = _mm_max_epu8(most, _mm_shuffle_epi32::<0xEE>(most));
    let least = _mm_min_epu8(least, _mm_shuffle_epi32::<0x55>(least));
    let most = _mm_max_epu8(most, _mm_shuffle_epi32::<0x55>(most));
    let texel = |v: __m128i| (_mm_cvtsi128_si32(v) as u32).to_le_bytes();
    let (mut low, mut high) = (texel(least), texel(most));

    // Four times the texel less the middle, so that nothing is rounded; red by green and blue by green, summed.
    let zero = _mm_setzero_si128();
    let sum = _mm_add_epi16(_mm_unpacklo_epi8(least, zero), _mm_unpacklo_epi8(most, zero));
    let middle = _mm_slli_epi16::<1>(_mm_unpacklo_epi64(sum, sum));
    let red_and_blue = _mm_set1_epi32(0xFFFF);
    let mut by_green = zero;
    for &row in texels {
        for pair in [_mm_unpacklo_epi8(row, zero), _mm_unpackhi_epi8(row, zero)] {
            let off = _mm_sub_epi16(_mm_slli_epi16::<2>(pair), middle);
            let green = _mm_shufflehi_epi16::<0x55>(_mm_shufflelo_epi16::<0x55>(off));
            by_green = _mm_add_epi32(by_green, _mm_madd_epi16(off, _mm_and_si128(green, red_and_blue)));
        }
    }
    let by_green = _mm_add_epi32(by_green, _mm_shuffle_epi32::<0x4E>(by_green));
    let falls = _mm_movemask_epi8(_mm_cmpgt_epi32(zero, by_green));
    let swapped = [falls & 1 != 0, false, falls & 0x10 != 0, false];
    for c in 0..4 {
        let inset = (high[c] - low[c]) >> 4;
        (low[c], high[c]) = (low[c] + inset, high[c] - inset);
        if swapped[c] {
            std::mem::swap(&mut low[c], &mut high[c]);
        }
    }
    (low, high)
}

/// `a × b / 65536`, as `pmulhw` rounds it.
fn high(a: u16, b: u16) -> u16 {
    ((u32::from(a) * u32::from(b)) >> 16) as u16
}

/// Three bits for each texel: which of the eight steps from `top` (0) to `low` (1) its alpha is nearest.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
fn alpha_codes(texels: &Rows, low: u8, top: u8) -> u64 {
    if low == top {
        // All alike, as an opaque block's are: at the lower end, code 1.
        return 0x2492_4924_9249;
    }
    let [a, b, c, d] = texels.map(|row| _mm_srli_epi32::<24>(row));
    let alphas = _mm_packus_epi16(_mm_packs_epi32(a, b), _mm_packs_epi32(c, d));
    let (low, top) = (u16::from(low), u16::from(top));
    // Half a step over the ends' sevenths, as 4682 / 65536 and 9363 / 65536.
    let half = high(top - low, 4682);
    let one = _mm_set1_epi8(1);
    // One more than how many of the limits it is not over.
    let mut under = one;
    for i in 0..7 {
        let limit = if i == 0 { low + half } else { high(i * top + (7 - i) * low, 9363) + half };
        let limit = _mm_set1_epi8(limit.min(255) as u8 as i8);
        under = _mm_sub_epi8(under, _mm_cmpeq_epi8(_mm_min_epu8(alphas, limit), alphas));
    }
    let step = _mm_and_si128(under, _mm_set1_epi8(7));
    let codes = _mm_xor_si128(step, _mm_and_si128(_mm_cmpgt_epi8(_mm_set1_epi8(2), step), one));
    // Three bits of each byte moved together.
    let packed = |x: u64| {
        let x = (x | x >> 5) & 0x003F_003F_003F_003F;
        let x = (x | x >> 10) & 0x0000_0FFF_0000_0FFF;
        (x | x >> 20) & 0xFF_FFFF
    };
    let [first, last] = halves(codes);
    packed(first) | packed(last) << 24
}

/// Two bits for each texel: which of the block's four colours it is nearest.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
fn colour_codes(texels: &Rows, low: [u8; 4], high_end: [u8; 4]) -> u32 {
    // The ends as the client takes them to come out of the block. It keeps six bits of the blue and five of the green
    // where the block keeps the reverse, so a texel between two colours can get the one next to its nearest.
    let kept = |[r, g, b, _]: [u8; 4]| {
        let (r, g, b) = (u16::from(r) & 0xF8, u16::from(g) & 0xF8, u16::from(b) & 0xFC);
        [r | r >> 5, g | g >> 5, b | b >> 6]
    };
    let (c0, c1) = (kept(high_end), kept(low));
    let third = |near: [u16; 3], far: [u16; 3]| std::array::from_fn(|c| high(2 * near[c] + far[c], 0x5556));
    let colours: [[u16; 3]; 4] = [c0, c1, third(c0, c1), third(c1, c0)];
    // The eight sums of the differences to a colour of each half of the block.
    let zero = _mm_setzero_si128();
    let rgb = _mm_set1_epi32(0xFF_FFFF);
    let d = colours.map(|[r, g, b]| {
        let colour = _mm_set1_epi64x(i64::from(r) | i64::from(g) << 8 | i64::from(b) << 16);
        let of_row = |row: __m128i| {
            let row = _mm_and_si128(row, rgb);
            let (a, b) = (_mm_unpacklo_epi32(row, zero), _mm_unpackhi_epi32(row, zero));
            _mm_packs_epi32(_mm_sad_epu8(a, colour), _mm_sad_epu8(b, colour))
        };
        // A sum has 64 bits, and each of the two packings halves it.
        let [a, b, c, d] = texels.map(of_row);
        [_mm_packs_epi32(a, b), _mm_packs_epi32(c, d)]
    });
    let codes = [0, 1].map(|half| {
        let further = |a: usize, b: usize| _mm_cmpgt_epi16(d[a][half], d[b][half]);
        let and = |a, b| _mm_and_si128(a, b);
        let inner = _mm_or_si128(and(further(0, 2), further(1, 2)), and(further(0, 3), further(1, 3)));
        let far = and(further(0, 3), further(2, 3));
        // 0 and 1 are the ends, 2 and 3 what lies between them, 2 nearer to 0.
        _mm_or_si128(and(inner, _mm_set1_epi16(2)), and(far, _mm_set1_epi16(1)))
    });
    // Two bits of each byte moved together.
    let packed = |x: u64| {
        let x = (x | x >> 6) & 0x000F_000F_000F_000F;
        let x = (x | x >> 12) & 0x0000_00FF_0000_00FF;
        ((x | x >> 24) & 0xFFFF) as u32
    };
    let [first, last] = halves(_mm_packus_epi16(codes[0], codes[1]));
    packed(first) | packed(last) << 16
}

/// The lower and the upper eight bytes.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
fn halves(v: __m128i) -> [u64; 2] {
    [_mm_cvtsi128_si64(v) as u64, _mm_cvtsi128_si64(_mm_unpackhi_epi64(v, v)) as u64]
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

    /// The portable encoder makes the blocks the SSE2 one does, whose vectors above are the client's.
    #[cfg(target_arch = "x86_64")]
    #[test]
    fn both_encoders_agree() {
        // xorshift64
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut random = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        // Blocks from flat to the whole range of each channel, about any middle, and some of 0 and 255 alone.
        let (width, height) = (256, 256);
        for round in 0..16 {
            let mut rgba = vec![0u8; width * height * 4];
            for y in (0..height).step_by(4) {
                for x in (0..width).step_by(4) {
                    let (base, spread) = (random().to_le_bytes(), random().to_le_bytes());
                    for at in (0..16).map(|i| ((y + i / 4) * width + x + i % 4) * 4) {
                        let noise = random().to_le_bytes();
                        for c in 0..4 {
                            let near = base[c].saturating_add(noise[c] & (0xFF >> (spread[c] & 7)));
                            rgba[at + c] = if round == 0 { 0u8.wrapping_sub(noise[c] & 1) } else { near };
                        }
                    }
                }
            }
            assert!(encode(&rgba, width, height) == portable::encode(&rgba, width, height), "round {round}");
        }
    }
}
