//! The IMA ADPCM variant of codec 2 (`FUN_140881150`, called per channel by `FUN_140879c30`).
//!
//! A block holds 36 bytes per channel, one channel after the other: the first sample (`i16`), the step index (`u8`),
//! a spare byte, then 32 bytes of 4-bit codes, low nibble first. The last nibble is unused, so a block is 64 samples.

/// Bytes of one channel in a block.
pub const CHANNEL_BLOCK: usize = 36;
/// Samples per channel in a block.
pub const BLOCK_FRAMES: usize = 64;

/// `DAT_1409a7790`.
const STEPS: [i16; 89] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118,
    130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796, 876, 963, 1060,
    1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484,
    7132, 7845, 8630, 9493, 10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];

/// `DAT_1409a7770`, by the code's low three bits.
const INDEX_STEPS: [i32; 8] = [-1, -1, -1, -1, 2, 4, 6, 8];

/// Decode one block of `channels` channels, appending [`BLOCK_FRAMES`] interleaved frames to `out`.
pub fn decode_block(block: &[u8], channels: usize, out: &mut Vec<f32>) {
    let start = out.len();
    out.resize(start + BLOCK_FRAMES * channels, 0.0);
    for (ch, data) in block.chunks_exact(CHANNEL_BLOCK).take(channels).enumerate() {
        let mut sample = i32::from(i16::from_le_bytes([data[0], data[1]]));
        let mut index = i32::from(data[2]).min(88);
        let mut put = |frame: usize, v: i32| out[start + frame * channels + ch] = v as f32 / 32768.0;
        put(0, sample);
        for frame in 1..BLOCK_FRAMES {
            let byte = data[4 + (frame - 1) / 2];
            let code = if frame % 2 == 1 { byte & 0xf } else { byte >> 4 };
            // The client scales the step by (2 * magnitude + 1) / 8, truncating, where the usual IMA decoder adds
            // up shifted steps.
            let delta = i32::from(STEPS[index as usize]) * i32::from((code & 7) * 2 + 1) / 8;
            sample = (if code & 8 != 0 { sample - delta } else { sample + delta }).clamp(-0x8000, 0x7fff);
            index = (index + INDEX_STEPS[usize::from(code & 7)]).clamp(0, 88);
            put(frame, sample);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_codes_low_nibble_first() {
        let mut block = [0u8; CHANNEL_BLOCK * 2];
        block[0..3].copy_from_slice(&[100, 0, 0]); // 100, step 7
        block[4] = 0x87; // +7 * 15 / 8 = 13, index 8 (step 16); then -16 * 1 / 8 = 2
        block[CHANNEL_BLOCK..CHANNEL_BLOCK + 2].copy_from_slice(&(-5i16).to_le_bytes());
        let mut out = Vec::new();
        decode_block(&block, 2, &mut out);
        assert_eq!(out.len(), BLOCK_FRAMES * 2);
        let left: Vec<i32> = out.iter().step_by(2).take(3).map(|v| (v * 32768.0) as i32).collect();
        assert_eq!(left, [100, 113, 111]);
        assert_eq!((out[1] * 32768.0) as i32, -5);
    }
}
