//! [`super`]'s blocks without SSE2, for a processor that is no x86-64, such as Apple's. Each step gives what its SSE2 twin
//! of the same name does, bit for bit. Its loops go over a block's 16 texels side by side, for the compiler to make vectors
//! of.

use super::{high, rgb565};

/// A block's 16 RGBA texels, row by row.
type Texels = [[u8; 4]; 16];

/// The BC3 blocks of `rgba`, a picture of `width` × `height` texels, both multiples of 4.
pub(crate) fn encode(rgba: &[u8], width: usize, height: usize) -> Vec<u8> {
    debug_assert!(width.is_multiple_of(4) && height.is_multiple_of(4) && rgba.len() == width * height * 4);
    let mut out = Vec::with_capacity(width * height);
    for rows in rgba.chunks_exact(width * 16) {
        for x in (0..width * 4).step_by(16) {
            let mut texels = [[0; 4]; 16];
            for (y, row) in texels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                row.as_flattened_mut().copy_from_slice(&rows[y * width * 4 + x..][..16]);
            }
            out.extend_from_slice(&block(&texels));
        }
    }
    out
}

fn block(texels: &Texels) -> [u8; 16] {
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

fn ends(texels: &Texels) -> ([u8; 4], [u8; 4]) {
    let (mut low, mut high) = ([u8::MAX; 4], [0u8; 4]);
    for texel in texels {
        for c in 0..4 {
            low[c] = low[c].min(texel[c]);
            high[c] = high[c].max(texel[c]);
        }
    }
    // Four times the texel less the middle, so that nothing is rounded; red by green and blue by green, summed.
    let middle: [i32; 3] = std::array::from_fn(|c| 2 * (i32::from(low[c]) + i32::from(high[c])));
    let (mut red, mut blue) = (0, 0);
    for texel in texels {
        let [r, g, b] = std::array::from_fn(|c| 4 * i32::from(texel[c]) - middle[c]);
        red += r * g;
        blue += b * g;
    }
    let swapped = [red < 0, false, blue < 0, false];
    for c in 0..4 {
        let inset = (high[c] - low[c]) >> 4;
        (low[c], high[c]) = (low[c] + inset, high[c] - inset);
        if swapped[c] {
            std::mem::swap(&mut low[c], &mut high[c]);
        }
    }
    (low, high)
}

fn alpha_codes(texels: &Texels, low: u8, top: u8) -> u64 {
    if low == top {
        return 0x2492_4924_9249;
    }
    let alphas = texels.map(|t| t[3]);
    let (low, top) = (u16::from(low), u16::from(top));
    let half = high(top - low, 4682);
    // One more than how many of the limits it is not over.
    let mut under = [1u8; 16];
    for i in 0..7 {
        let limit = if i == 0 { low + half } else { high(i * top + (7 - i) * low, 9363) + half };
        let limit = limit.min(255) as u8;
        for (under, &alpha) in under.iter_mut().zip(&alphas) {
            *under += u8::from(alpha <= limit);
        }
    }
    let code = |under: u8| {
        let step = under & 7;
        step ^ u8::from(step < 2)
    };
    under.iter().rev().fold(0, |codes, &under| codes << 3 | u64::from(code(under)))
}

fn colour_codes(texels: &Texels, low: [u8; 4], high_end: [u8; 4]) -> u32 {
    // The ends as the client takes them to come out of the block, five bits of green and six of blue.
    let kept = |[r, g, b, _]: [u8; 4]| {
        let (r, g, b) = (u16::from(r) & 0xF8, u16::from(g) & 0xF8, u16::from(b) & 0xFC);
        [r | r >> 5, g | g >> 5, b | b >> 6]
    };
    let (c0, c1) = (kept(high_end), kept(low));
    let third = |near: [u16; 3], far: [u16; 3]| std::array::from_fn(|c| high(2 * near[c] + far[c], 0x5556));
    let colours: [[u16; 3]; 4] = [c0, c1, third(c0, c1), third(c1, c0)];
    // Each texel's sum of the differences to each colour.
    let d = colours.map(|colour| texels.map(|t| (0..3).map(|c| u16::from(t[c]).abs_diff(colour[c])).sum::<u16>()));
    let code = |i: usize| {
        let further = |a: usize, b: usize| d[a][i] > d[b][i];
        let inner = further(0, 2) & further(1, 2) | further(0, 3) & further(1, 3);
        let far = further(0, 3) & further(2, 3);
        // 0 and 1 are the ends, 2 and 3 what lies between them, 2 nearer to 0.
        u32::from(inner) << 1 | u32::from(far)
    };
    (0..16).rev().fold(0, |codes, i| codes << 2 | code(i))
}
