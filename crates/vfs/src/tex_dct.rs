//! WildStar `.tex` **storage mode 1** decoder: a bespoke JPEG-like DCT codec.
//!
//! This is the format WildStar uses for most in-world colour and normal maps.
//! It is JPEG-shaped — baseline Huffman entropy coding, a zig-zag AC scan, a
//! scaled quantization table, and an 8×8 inverse DCT — but with its own channel
//! layout. There are four channels (Y, Co, Cg, A in YCoCg modes) and three
//! "pixel modes":
//!
//! * mode 0 — colour with 2×2 chroma subsampling (16×16 MCUs; Y and A carry four
//!   8×8 blocks each, Co/Cg one),
//! * mode 1 — normal maps (8×8 MCUs, no subsampling, not YCoCg),
//! * mode 2 — colour without subsampling (8×8 MCUs, YCoCg).
//!
//! The client's decoder is `FUN_1402affc0` (scaled quantization tables) with a function per pixel mode under it
//! (`FUN_1402bdc20`, `FUN_1402bf7d0`, `FUN_1402bea10`): an entropy decode, `FUN_1402c0070`, and an inverse DCT of 16-bit
//! integers, `FUN_1402bd690`. This one does the same sums in the same widths, so its texels are the client's to the last
//! bit; checked against what those functions make of 36 of the archives' textures, 12 of each mode, at every mip
//! (2026-12-26). Output is tightly packed RGBA8, `width * height * 4` bytes.

// --- entropy / quantization tables -------------------------------------------

#[rustfmt::skip]
const ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5,
    12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28,
    35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51,
    58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

#[rustfmt::skip]
const LUMA_QUANT: [i32; 64] = [
    16, 11, 10, 16, 24, 40, 51, 61,
    12, 12, 14, 19, 26, 58, 60, 55,
    14, 13, 16, 24, 40, 57, 69, 56,
    14, 17, 22, 29, 51, 87, 80, 62,
    18, 22, 37, 56, 68, 109, 103, 77,
    24, 35, 55, 64, 81, 104, 113, 92,
    49, 64, 78, 87, 103, 121, 120, 101,
    72, 92, 95, 98, 112, 100, 103, 99,
];

#[rustfmt::skip]
const CHROMA_QUANT: [i32; 64] = [
    17, 18, 24, 47, 99, 99, 99, 99,
    18, 21, 26, 66, 99, 99, 99, 99,
    24, 26, 56, 99, 99, 99, 99, 99,
    47, 66, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99,
];

const LUMA_DC_BITS: [u8; 16] = [0, 1, 5, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0];
const LUMA_DC_VALUES: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

const CHROMA_DC_BITS: [u8; 16] = [0, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0];
const CHROMA_DC_VALUES: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

const LUMA_AC_BITS: [u8; 16] = [0, 2, 1, 3, 3, 2, 4, 3, 5, 5, 4, 4, 0, 0, 1, 0x7D];

#[rustfmt::skip]
const LUMA_AC_VALUES: [u8; 162] = [
    0x01,0x02,0x03,0x00,0x04,0x11,0x05,0x12,0x21,0x31,0x41,0x06,0x13,0x51,0x61,0x07,
    0x22,0x71,0x14,0x32,0x81,0x91,0xA1,0x08,0x23,0x42,0xB1,0xC1,0x15,0x52,0xD1,0xF0,
    0x24,0x33,0x62,0x72,0x82,0x09,0x0A,0x16,0x17,0x18,0x19,0x1A,0x25,0x26,0x27,0x28,
    0x29,0x2A,0x34,0x35,0x36,0x37,0x38,0x39,0x3A,0x43,0x44,0x45,0x46,0x47,0x48,0x49,
    0x4A,0x53,0x54,0x55,0x56,0x57,0x58,0x59,0x5A,0x63,0x64,0x65,0x66,0x67,0x68,0x69,
    0x6A,0x73,0x74,0x75,0x76,0x77,0x78,0x79,0x7A,0x83,0x84,0x85,0x86,0x87,0x88,0x89,
    0x8A,0x92,0x93,0x94,0x95,0x96,0x97,0x98,0x99,0x9A,0xA2,0xA3,0xA4,0xA5,0xA6,0xA7,
    0xA8,0xA9,0xAA,0xB2,0xB3,0xB4,0xB5,0xB6,0xB7,0xB8,0xB9,0xBA,0xC2,0xC3,0xC4,0xC5,
    0xC6,0xC7,0xC8,0xC9,0xCA,0xD2,0xD3,0xD4,0xD5,0xD6,0xD7,0xD8,0xD9,0xDA,0xE1,0xE2,
    0xE3,0xE4,0xE5,0xE6,0xE7,0xE8,0xE9,0xEA,0xF1,0xF2,0xF3,0xF4,0xF5,0xF6,0xF7,0xF8,
    0xF9,0xFA,
];

const CHROMA_AC_BITS: [u8; 16] = [0, 2, 1, 2, 4, 4, 3, 4, 7, 5, 4, 4, 0, 1, 2, 0x77];

#[rustfmt::skip]
const CHROMA_AC_VALUES: [u8; 162] = [
    0x00,0x01,0x02,0x03,0x11,0x04,0x05,0x21,0x31,0x06,0x12,0x41,0x51,0x07,0x61,0x71,
    0x13,0x22,0x32,0x81,0x08,0x14,0x42,0x91,0xA1,0xB1,0xC1,0x09,0x23,0x33,0x52,0xF0,
    0x15,0x62,0x72,0xD1,0x0A,0x16,0x24,0x34,0xE1,0x25,0xF1,0x17,0x18,0x19,0x1A,0x26,
    0x27,0x28,0x29,0x2A,0x35,0x36,0x37,0x38,0x39,0x3A,0x43,0x44,0x45,0x46,0x47,0x48,
    0x49,0x4A,0x53,0x54,0x55,0x56,0x57,0x58,0x59,0x5A,0x63,0x64,0x65,0x66,0x67,0x68,
    0x69,0x6A,0x73,0x74,0x75,0x76,0x77,0x78,0x79,0x7A,0x82,0x83,0x84,0x85,0x86,0x87,
    0x88,0x89,0x8A,0x92,0x93,0x94,0x95,0x96,0x97,0x98,0x99,0x9A,0xA2,0xA3,0xA4,0xA5,
    0xA6,0xA7,0xA8,0xA9,0xAA,0xB2,0xB3,0xB4,0xB5,0xB6,0xB7,0xB8,0xB9,0xBA,0xC2,0xC3,
    0xC4,0xC5,0xC6,0xC7,0xC8,0xC9,0xCA,0xD2,0xD3,0xD4,0xD5,0xD6,0xD7,0xD8,0xD9,0xDA,
    0xE2,0xE3,0xE4,0xE5,0xE6,0xE7,0xE8,0xE9,0xEA,0xF2,0xF3,0xF4,0xF5,0xF6,0xF7,0xF8,
    0xF9,0xFA,
];

// --- Huffman decode table -----------------------------------------------------

/// Bits a [`Huff`] decodes in one table lookup.
const LOOKUP_BITS: u32 = 9;

struct Huff {
    min_code: [i32; 17],
    max_code: [i32; 18],
    val_ptr: [usize; 17],
    values: &'static [u8],
    /// For each `LOOKUP_BITS`-bit prefix, the code's length and value when the code is that short (length 0:
    /// longer, decode bit by bit).
    lookup: [(u8, u8); 1 << LOOKUP_BITS],
}

impl Huff {
    fn new(bits: &[u8; 16], values: &'static [u8]) -> Huff {
        let mut huff = Huff::canonical(bits, values);
        // Each prefix's entry is what the bit-by-bit decode makes of it, so the two always agree.
        for prefix in 0..1u32 << LOOKUP_BITS {
            let bytes = (prefix << (16 - LOOKUP_BITS)).to_be_bytes();
            let mut r = BitReader::new(&bytes[2..], 0, 2);
            let value = huff.decode_slow(&mut r);
            let used = r.consumed();
            if used <= LOOKUP_BITS {
                huff.lookup[prefix as usize] = (used as u8, value);
            }
        }
        huff
    }

    fn canonical(bits: &[u8; 16], values: &'static [u8]) -> Huff {
        let mut min_code = [0i32; 17];
        let mut max_code = [0i32; 18];
        let mut val_ptr = [0usize; 17];
        let mut code = 0i32;
        let mut k = 0usize;
        for len in 1..=16usize {
            val_ptr[len] = k;
            min_code[len] = code;
            code += bits[len - 1] as i32;
            k += bits[len - 1] as usize;
            max_code[len] = if bits[len - 1] == 0 { -1 } else { code - 1 };
            code <<= 1;
        }
        max_code[17] = i32::MAX;
        Huff {
            min_code,
            max_code,
            val_ptr,
            values,
            lookup: [(0, 0); 1 << LOOKUP_BITS],
        }
    }

    fn decode(&self, r: &mut BitReader) -> u8 {
        let (len, value) = self.lookup[r.peek(LOOKUP_BITS) as usize];
        if len != 0 {
            r.consume(u32::from(len));
            return value;
        }
        self.decode_slow(r)
    }

    /// One code read a bit at a time: the canonical decode the lookup table is built from.
    fn decode_slow(&self, r: &mut BitReader) -> u8 {
        let mut code = r.bit();
        for len in 1..=16usize {
            if self.max_code[len] >= 0 && code <= self.max_code[len] {
                let idx = self.val_ptr[len] + (code - self.min_code[len]) as usize;
                return self.values.get(idx).copied().unwrap_or(0);
            }
            code = (code << 1) | r.bit();
        }
        0
    }
}

/// MSB-first bits of `data[start..start + length]`, then zero bits for ever past the end.
struct BitReader<'a> {
    data: &'a [u8],
    /// The next byte to load into `acc`.
    pos: usize,
    end: usize,
    /// Bits loaded and not consumed, from the top bit down.
    acc: u64,
    /// How many of `acc`'s top bits are loaded.
    n: u32,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8], start: usize, length: usize) -> BitReader<'a> {
        BitReader {
            data,
            pos: start,
            end: (start + length).min(data.len()),
            acc: 0,
            n: 0,
        }
    }

    fn refill(&mut self) {
        while self.n <= 56 {
            let byte = if self.pos < self.end { self.data[self.pos] } else { 0 };
            self.pos += 1;
            self.acc |= u64::from(byte) << (56 - self.n);
            self.n += 8;
        }
    }

    /// The next `k` bits (1..=32) without consuming them.
    fn peek(&mut self, k: u32) -> u32 {
        if self.n < k {
            self.refill();
        }
        (self.acc >> (64 - k)) as u32
    }

    fn consume(&mut self, k: u32) {
        self.acc <<= k;
        self.n -= k;
    }

    /// Bits consumed since the start (for [`Huff::new`]; the reader must start at offset 0).
    fn consumed(&self) -> u32 {
        self.pos as u32 * 8 - self.n
    }

    fn bit(&mut self) -> i32 {
        let v = self.peek(1) as i32;
        self.consume(1);
        v
    }

    fn bits(&mut self, n: u32) -> i32 {
        if n == 0 {
            return 0;
        }
        let v = self.peek(n) as i32;
        self.consume(n);
        v
    }
}

fn extend(v: i32, n: u32) -> i32 {
    if n == 0 {
        0
    } else if v < (1 << (n - 1)) {
        v + 1 - (1 << n)
    } else {
        v
    }
}

fn scale_quant(base: &[i32; 64], quality: u8) -> [f32; 64] {
    let scale = (200.0 - 2.0 * quality as f32) * 0.01;
    let mut q = [0.0f32; 64];
    for i in 0..64 {
        q[i] = (scale * base[i] as f32).clamp(1.0, 255.0);
    }
    q
}

/// What a row of the inverse DCT multiplies by, for rows 0 and 4, 1 and 7, 2 and 6, 3 and 5 (`0x140aed560`): for each of
/// the row's four outputs the factors of its coefficients 0, 2, 4, 6 and of its 1, 3, 5, 7.
#[rustfmt::skip]
const ROW_FACTORS: [[[i32; 8]; 4]; 4] = [
    [
        [16384, 21407, 16384, 8867, 22725, 19266, 12873, 4520],
        [16384, 8867, -16384, -21407, 19266, -4520, -22725, -12873],
        [16384, -8867, -16384, 21407, 12873, -22725, 4520, 19266],
        [16384, -21407, 16384, -8867, 4520, -12873, 19266, -22725],
    ],
    [
        [22725, 29692, 22725, 12299, 31521, 26722, 17855, 6270],
        [22725, 12299, -22725, -29692, 26722, -6270, -31521, -17855],
        [22725, -12299, -22725, 29692, 17855, -31521, 6270, 26722],
        [22725, -29692, 22725, -12299, 6270, -17855, 26722, -31521],
    ],
    [
        [21407, 27969, 21407, 11585, 29692, 25172, 16819, 5906],
        [21407, 11585, -21407, -27969, 25172, -5906, -29692, -16819],
        [21407, -11585, -21407, 27969, 16819, -29692, 5906, 25172],
        [21407, -27969, 21407, -11585, 5906, -16819, 25172, -29692],
    ],
    [
        [19266, 25172, 19266, 10426, 26722, 22654, 15137, 5315],
        [19266, 10426, -19266, -25172, 22654, -5315, -26722, -15137],
        [19266, -10426, -19266, 25172, 15137, -26722, 5315, 22654],
        [19266, -25172, 19266, -10426, 5315, -15137, 22654, -26722],
    ],
];
const FACTORS_OF_ROW: [usize; 8] = [0, 1, 2, 3, 0, 3, 2, 1];

/// The inverse DCT of `block`, row by row, in the client's 16-bit integers (`FUN_1402bd690`).
fn idct(block: &[i16; 64]) -> [i16; 64] {
    let mut rows = [[0i16; 8]; 8];
    for ((row, out), of) in block.as_chunks::<8>().0.iter().zip(&mut rows).zip(FACTORS_OF_ROW) {
        if *row == [0; 8] {
            continue;
        }
        let r = row.map(i32::from);
        for (i, f) in ROW_FACTORS[of].iter().enumerate() {
            // A pair's sum fits; what they add up to may wrap.
            let even = (r[0] * f[0] + r[2] * f[1]).wrapping_add(r[4] * f[2] + r[6] * f[3]).wrapping_add(2048);
            let odd = (r[1] * f[4] + r[3] * f[5]).wrapping_add(r[5] * f[6] + r[7] * f[7]);
            let clamp = |v: i32| (v >> 12).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
            out[i] = clamp(even.wrapping_add(odd));
            out[7 - i] = clamp(even.wrapping_sub(odd));
        }
    }
    let mut out = [0i16; 64];
    // tan(pi / 16), tan(2 pi / 16), and tan(3 pi / 16) and cos(pi / 4) less 1, in 65536ths.
    const TAN_1: i16 = 13036;
    const TAN_2: i16 = 27146;
    const TAN_3: i16 = -21746;
    const COS_4: i16 = -19195;
    let high = |a: i16, b: i16| ((i32::from(a) * i32::from(b)) >> 16) as i16;
    let add = i16::wrapping_add;
    let sub = i16::wrapping_sub;
    for x in 0..8 {
        let [r0, r1, r2, r3, r4, r5, r6, r7]: [i16; 8] = std::array::from_fn(|y| rows[y][x]);
        let p17 = add(r1, high(r7, TAN_1));
        let m17 = sub(high(r1, TAN_1), r7);
        let p35 = add(add(high(r5, TAN_3), r5), r3);
        let m35 = sub(r5, add(high(r3, TAN_3), r3));
        let b0 = add(add(p17, p35), 1);
        let b3 = add(m17, m35);
        let (p, m) = (sub(p17, p35), add(sub(m17, m35), 1));
        let turned = |v: i16| add(high(v, COS_4), v) | 1;
        let (b1, b2) = (turned(add(p, m)), turned(sub(p, m)));
        let (p04, m04) = (add(r0, r4), sub(r0, r4));
        let p26 = add(high(r6, TAN_2), r2);
        let m26 = sub(high(r2, TAN_2), r6);
        let (a0, a1) = (add(add(p04, p26), 16), add(add(m04, m26), 16));
        let (a2, a3) = (add(sub(m04, m26), 15), add(sub(p04, p26), 15));
        for (y, a, b) in [(0, a0, b0), (1, a1, b1), (2, a2, b2), (3, a3, b3)] {
            out[y * 8 + x] = add(a, b) >> 5;
            out[(7 - y) * 8 + x] = sub(a, b) >> 5;
        }
    }
    out
}

/// Decode one mip level of a storage-mode-1 texture to RGBA8.
#[allow(clippy::too_many_arguments)]
pub fn decode_level(
    data: &[u8],
    offset: usize,
    length: usize,
    width: usize,
    height: usize,
    pixel_mode: u32,
    quality: [u8; 4],
    is_constant: [bool; 4],
    constant_value: [u8; 4],
) -> Vec<u8> {
    let y_co_cg = pixel_mode != 1;
    let mode_zero = pixel_mode == 0;

    let quant_base: [&[i32; 64]; 4] = if y_co_cg {
        [&LUMA_QUANT, &CHROMA_QUANT, &CHROMA_QUANT, &LUMA_QUANT]
    } else {
        [&LUMA_QUANT, &LUMA_QUANT, &LUMA_QUANT, &LUMA_QUANT]
    };
    let chroma_huff: [bool; 4] = if y_co_cg {
        [false, true, true, false]
    } else {
        [false; 4]
    };

    let mut quant = [[0.0f32; 64]; 4];
    for c in 0..4 {
        quant[c] = scale_quant(quant_base[c], quality[c]);
    }

    // The four fixed tables, built once.
    static TABLES: std::sync::OnceLock<[Huff; 4]> = std::sync::OnceLock::new();
    let [luma_dc, luma_ac, chroma_dc, chroma_ac] = TABLES.get_or_init(|| {
        [
            Huff::new(&LUMA_DC_BITS, &LUMA_DC_VALUES),
            Huff::new(&LUMA_AC_BITS, &LUMA_AC_VALUES),
            Huff::new(&CHROMA_DC_BITS, &CHROMA_DC_VALUES),
            Huff::new(&CHROMA_AC_BITS, &CHROMA_AC_VALUES),
        ]
    });

    let mut reader = BitReader::new(data, offset, length);
    let mut pred = [0i16; 4];

    let mcu_size = if mode_zero { 16 } else { 8 };
    let mcu_x = width.div_ceil(mcu_size);
    let mcu_y = height.div_ceil(mcu_size);

    let mut comp_blocks: [usize; 4] = if mode_zero { [4, 1, 1, 4] } else { [1, 1, 1, 1] };
    for c in 0..4 {
        if is_constant[c] {
            comp_blocks[c] = 0;
        }
    }
    let comp_bw: [usize; 4] = if mode_zero { [2, 1, 1, 2] } else { [1, 1, 1, 1] };
    let comp_bh: [usize; 4] = if mode_zero { [2, 1, 1, 2] } else { [1, 1, 1, 1] };

    let cw = if mode_zero { width.div_ceil(2) } else { width };
    let chh = if mode_zero { height.div_ceil(2) } else { height };

    // Luma and alpha as bytes, chroma about 0; in pixel mode 1 all four are the same kind of channel.
    let mut plane_y = vec![0u8; width * height];
    let mut plane_a = vec![0u8; width * height];
    let mut plane_co = vec![0i16; cw * chh];
    let mut plane_cg = vec![0i16; cw * chh];
    let level = |v: i16| (i32::from(v) + 128).clamp(0, 255) as u8;
    let chroma = |v: i16| if y_co_cg { v.clamp(-256, 255) } else { i16::from(level(v)) };

    for c in 0..4 {
        if !is_constant[c] {
            continue;
        }
        let v = constant_value[c];
        let about = i16::from(v) - if y_co_cg { 128 } else { 0 };
        match c {
            0 => plane_y.fill(v),
            3 => plane_a.fill(v),
            1 => plane_co.fill(about),
            _ => plane_cg.fill(about),
        }
    }

    let mut coef = [0i16; 64];

    for my in 0..mcu_y {
        for mx in 0..mcu_x {
            for comp in 0..4 {
                let blocks = comp_blocks[comp];
                let bw = comp_bw[comp];
                let bh = comp_bh[comp];

                for b in 0..blocks {
                    coef.fill(0);

                    let dc_table = if chroma_huff[comp] { &chroma_dc } else { &luma_dc };
                    let ac_table = if chroma_huff[comp] { &chroma_ac } else { &luma_ac };

                    let t = dc_table.decode(&mut reader) as u32;
                    pred[comp] = pred[comp].wrapping_add(extend(reader.bits(t), t) as i16);
                    // To 32 bits toward zero, and the low half of that kept.
                    let scaled = |v: i16, z: usize| (f32::from(v) * quant[comp][z]) as i32 as i16;
                    coef[0] = scaled(pred[comp], 0);

                    let mut k = 1usize;
                    while k < 64 {
                        let rs = ac_table.decode(&mut reader) as u32;
                        let run = (rs >> 4) as usize;
                        let size = rs & 15;

                        if size == 0 {
                            if run != 15 {
                                break;
                            }
                            k += 16;
                            continue;
                        }

                        k += run;
                        if k > 63 {
                            break;
                        }

                        let z = ZIGZAG[k];
                        coef[z] = scaled(extend(reader.bits(size), size) as i16, z);
                        k += 1;
                    }

                    let pixels = idct(&coef);

                    // Each block covers 8×8 texels of its plane, one texel per sample: Y and A blocks tile a
                    // 16×16 MCU 2×2 in mode 0, and a chroma block is its plane's 8×8 there (the plane is
                    // subsampled); in modes 1 and 2 every block is the 8×8 MCU.
                    let full_res = comp == 0 || comp == 3 || !mode_zero;
                    debug_assert!(
                        if full_res { mcu_size == bw * 8 && mcu_size == bh * 8 } else { bw == 1 && bh == 1 },
                        "a block is one texel per sample"
                    );
                    let ox = mx * if full_res { mcu_size } else { 8 } + (b % bw) * 8;
                    let oy = my * if full_res { mcu_size } else { 8 } + (b / bw) * 8;
                    let (pw, ph) = if full_res { (width, height) } else { (cw, chh) };
                    let xs = pw.saturating_sub(ox).min(8);
                    let ys = if xs == 0 { 0 } else { ph.saturating_sub(oy).min(8) };
                    for (y, src) in pixels.as_chunks::<8>().0.iter().enumerate().take(ys) {
                        let at = (oy + y) * pw + ox..(oy + y) * pw + ox + xs;
                        match comp {
                            0 => plane_y[at].iter_mut().zip(src).for_each(|(d, &v)| *d = level(v)),
                            3 => plane_a[at].iter_mut().zip(src).for_each(|(d, &v)| *d = level(v)),
                            1 => plane_co[at].iter_mut().zip(src).for_each(|(d, &v)| *d = chroma(v)),
                            _ => plane_cg[at].iter_mut().zip(src).for_each(|(d, &v)| *d = chroma(v)),
                        }
                    }
                }
            }
        }
    }

    let mut out = vec![0u8; width * height * 4];
    let byte = |v: i16| v.clamp(0, 255);
    for y in 0..height {
        let cy = if mode_zero { y >> 1 } else { y };
        let row_y = &plane_y[y * width..][..width];
        let row_a = &plane_a[y * width..][..width];
        let row_co = &plane_co[cy * cw..][..cw];
        let row_cg = &plane_cg[cy * cw..][..cw];
        let row_out = out[y * width * 4..][..width * 4].as_chunks_mut::<4>().0;
        // One loop per layout, without branches inside, so each vectorises.
        let ycocg = |o: &mut [u8; 4], yv: u8, co: i16, cg: i16, a: u8| {
            let t = i16::from(yv) - (cg >> 1);
            // The red is got from the blue as it is kept, not as it came out.
            let blue = byte(t - (co >> 1));
            *o = [byte(blue + co) as u8, byte(t + cg) as u8, blue as u8, a];
        };
        match (y_co_cg, mode_zero) {
            (true, true) => {
                for (x, o) in row_out.iter_mut().enumerate() {
                    ycocg(o, row_y[x], row_co[x >> 1], row_cg[x >> 1], row_a[x]);
                }
            }
            (true, false) => {
                for (x, o) in row_out.iter_mut().enumerate() {
                    ycocg(o, row_y[x], row_co[x], row_cg[x], row_a[x]);
                }
            }
            (false, _) => {
                for (x, o) in row_out.iter_mut().enumerate() {
                    *o = [row_a[x], row_co[x] as u8, row_cg[x] as u8, row_y[x]];
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn huff_builds_and_decodes_first_symbol() {
        // A single all-zero bit stream should decode the first (shortest) symbol.
        let h = Huff::new(&LUMA_DC_BITS, &LUMA_DC_VALUES);
        let data = [0u8; 4];
        let mut r = BitReader::new(&data, 0, 4);
        // The shortest luma DC code (length 2, value 0) is "00".
        assert_eq!(h.decode(&mut r), 0);
    }

    #[test]
    fn table_lookup_decodes_as_bit_by_bit() {
        // Every table, over a pseudo-random stream: the lookup path and the canonical decode read the same symbols
        // and leave the reader at the same bit.
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let data: Vec<u8> = (0..4096)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                seed as u8
            })
            .collect();
        for (bits, values) in [
            (&LUMA_DC_BITS, &LUMA_DC_VALUES[..]),
            (&LUMA_AC_BITS, &LUMA_AC_VALUES[..]),
            (&CHROMA_DC_BITS, &CHROMA_DC_VALUES[..]),
            (&CHROMA_AC_BITS, &CHROMA_AC_VALUES[..]),
        ] {
            let values: &'static [u8] = Box::leak(values.to_vec().into_boxed_slice());
            let h = Huff::new(bits, values);
            let (mut fast, mut slow) = (BitReader::new(&data, 0, data.len()), BitReader::new(&data, 0, data.len()));
            for _ in 0..8000 {
                assert_eq!(h.decode(&mut fast), h.decode_slow(&mut slow));
                assert_eq!(fast.consumed(), slow.consumed());
            }
        }
    }

    #[test]
    fn decodes_coded_blocks_in_every_pixel_mode() {
        // No constant channel, so every block goes through the entropy decode, the IDCT and the plane writes,
        // including mode 0's subsampled chroma; an odd size leaves partial blocks at the edges.
        let data: Vec<u8> = (0..4096u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect();
        for mode in 0..3 {
            let out = decode_level(&data, 0, data.len(), 37, 21, mode, [50; 4], [false; 4], [0; 4]);
            assert_eq!(out.len(), 37 * 21 * 4, "mode {mode}");
        }
    }

    #[rustfmt::skip]
    const VECTOR_IN: [(usize, i16); 16] = [
        (0, -412), (1, 300), (2, -77), (8, 151), (9, -260), (10, 45), (16, 88), (17, 30),
        (24, -120), (27, 66), (33, -51), (40, 97), (48, -33), (63, 255), (5, -140), (47, -300),
    ];
    #[rustfmt::skip]
    const VECTOR_OUT: [i16; 64] = [
        -44, 5, -70, -21, -17, 29, -49, -3,
        -33, -20, 7, -81, 27, -65, -45, -36,
        -28, -1, 35, -62, 28, -77, -52, -34,
        -65, 79, -114, 90, -134, 58, -153, -21,
        -42, -106, 29, -219, 58, -207, -95, -177,
        -34, 12, -94, -57, -110, -95, -231, -206,
        27, 85, -15, 10, -67, -67, -202, -169,
        13, 39, 49, -54, -15, -145, -173, -173,
    ];

    #[test]
    fn the_inverse_dct_is_the_clients() {
        // A block of coefficients as the client dequantizes them, and what `FUN_1402bd690` makes of it.
        let mut block = [0i16; 64];
        for (at, v) in VECTOR_IN {
            block[at] = v;
        }
        assert_eq!(idct(&block), VECTOR_OUT);
    }

    #[test]
    fn constant_planes_produce_uniform_output() {
        // All channels constant -> a flat image, no entropy stream consumed.
        let out = decode_level(
            &[],
            0,
            0,
            8,
            8,
            0,
            [50, 50, 50, 50],
            [true, true, true, true],
            [200, 128, 128, 255],
        );
        assert_eq!(out.len(), 8 * 8 * 4);
        // Co=Cg=128 (-> 0 after the -128 fill), Y=200 -> grey ~200, A=255.
        for px in out.as_chunks::<4>().0 {
            assert_eq!(px[0], px[1]);
            assert_eq!(px[1], px[2]);
            assert_eq!(px[3], 255);
            assert!((px[0] as i32 - 200).abs() <= 1);
        }
    }
}
