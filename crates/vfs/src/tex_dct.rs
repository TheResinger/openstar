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
//! Verified against real data (the archives' mode-1 textures decode and render
//! as the real client shows them). **PROVISIONAL**: the Huffman and
//! quantization tables below are not yet traced to the client's decoder in
//! `WildStar64.exe`. Output is tightly
//! packed RGBA8, `width * height * 4` bytes. For normal maps (pixel mode 1) the
//! caller still applies the Z-reconstruction repack.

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

fn cos_table() -> [f32; 64] {
    let mut t = [0.0f32; 64];
    for u in 0..8 {
        for x in 0..8 {
            t[u * 8 + x] = ((2 * x + 1) as f32 * u as f32 * std::f32::consts::PI / 16.0).cos();
        }
    }
    t
}

/// The 8×8 inverse DCT, as two passes of sums: each output adds `c * cos` over the coefficients `c` in order.
/// The eight outputs of a row are summed side by side (the same terms in the same order for each, so the same
/// result, but vectorised), and zero coefficients are left out: they add an exact zero.
fn idct(block: &[f32; 64], cos: &[f32; 64], out: &mut [f32; 64]) {
    let mut tmp = [0.0f32; 64];
    // Columns u with a non-zero coefficient (an all-zero column's `tmp` entries stay zero).
    let mut columns = 0u8;
    for u in 0..8 {
        let mut s = [0.0f32; 8];
        let mut any = false;
        for v in 0..8 {
            let b = block[v * 8 + u];
            if b == 0.0 {
                continue;
            }
            any = true;
            let cv = if v == 0 { 0.707_106_77 } else { 1.0 };
            let c = cv * b;
            let row: &[f32; 8] = cos[v * 8..v * 8 + 8].try_into().unwrap();
            for x in 0..8 {
                s[x] += c * row[x];
            }
        }
        if !any {
            continue;
        }
        columns |= 1 << u;
        for x in 0..8 {
            tmp[x * 8 + u] = s[x] * 0.5;
        }
    }
    for y in 0..8 {
        let mut s = [0.0f32; 8];
        for u in 0..8 {
            if columns & (1 << u) == 0 {
                continue;
            }
            let cu = if u == 0 { 0.707_106_77 } else { 1.0 };
            let c = cu * tmp[y * 8 + u];
            let row: &[f32; 8] = cos[u * 8..u * 8 + 8].try_into().unwrap();
            for x in 0..8 {
                s[x] += c * row[x];
            }
        }
        for x in 0..8 {
            out[y * 8 + x] = s[x] * 0.5;
        }
    }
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

    let cos = cos_table();
    let mut reader = BitReader::new(data, offset, length);
    let mut pred = [0i32; 4];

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

    let mut plane_y = vec![0.0f32; width * height];
    let mut plane_a = vec![0.0f32; width * height];
    let mut plane_co = vec![0.0f32; cw * chh];
    let mut plane_cg = vec![0.0f32; cw * chh];

    for c in 0..4 {
        if !is_constant[c] {
            continue;
        }
        let v = constant_value[c] as f32;
        let fill = if (c == 1 || c == 2) && y_co_cg { v - 128.0 } else { v };
        match c {
            0 => plane_y.fill(fill),
            3 => plane_a.fill(fill),
            1 => plane_co.fill(fill),
            _ => plane_cg.fill(fill),
        }
    }

    let mut coef = [0.0f32; 64];
    let mut pixels = [0.0f32; 64];

    for my in 0..mcu_y {
        for mx in 0..mcu_x {
            for comp in 0..4 {
                let blocks = comp_blocks[comp];
                let bw = comp_bw[comp];
                let bh = comp_bh[comp];

                for b in 0..blocks {
                    coef.fill(0.0);

                    let dc_table = if chroma_huff[comp] { &chroma_dc } else { &luma_dc };
                    let ac_table = if chroma_huff[comp] { &chroma_ac } else { &luma_ac };

                    let t = dc_table.decode(&mut reader) as u32;
                    pred[comp] += extend(reader.bits(t), t);
                    coef[0] = pred[comp] as f32 * quant[comp][0];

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
                        coef[z] = extend(reader.bits(size), size) as f32 * quant[comp][z];
                        k += 1;
                    }

                    idct(&coef, &cos, &mut pixels);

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
                    let (plane, pw, ph) = match comp {
                        0 => (&mut plane_y, width, height),
                        3 => (&mut plane_a, width, height),
                        1 => (&mut plane_co, cw, chh),
                        _ => (&mut plane_cg, cw, chh),
                    };
                    let xs = pw.saturating_sub(ox).min(8);
                    let level = |v: f32| (v + 128.0).clamp(0.0, 255.0);
                    let chroma = |v: f32| {
                        if mode_zero {
                            v
                        } else if y_co_cg {
                            v.clamp(-256.0, 255.0)
                        } else {
                            (v + 128.0).clamp(0.0, 255.0) - 128.0
                        }
                    };
                    let ys = if xs == 0 { 0 } else { ph.saturating_sub(oy).min(8) };
                    for y in 0..ys {
                        let dst = &mut plane[(oy + y) * pw + ox..][..xs];
                        let src = &pixels[y * 8..y * 8 + xs];
                        if comp == 0 || comp == 3 {
                            for (d, &v) in dst.iter_mut().zip(src) {
                                *d = level(v);
                            }
                        } else {
                            for (d, &v) in dst.iter_mut().zip(src) {
                                *d = chroma(v);
                            }
                        }
                    }
                }
            }
        }
    }

    let mut out = vec![0u8; width * height * 4];
    let byte = |v: f32| v.clamp(0.0, 255.0) as u8;
    for y in 0..height {
        let cy = if mode_zero { y >> 1 } else { y };
        let row_y = &plane_y[y * width..][..width];
        let row_a = &plane_a[y * width..][..width];
        let row_co = &plane_co[cy * cw..][..cw];
        let row_cg = &plane_cg[cy * cw..][..cw];
        let row_out = out[y * width * 4..][..width * 4].as_chunks_mut::<4>().0;
        // One loop per layout, without branches inside, so each vectorises.
        let ycocg = |o: &mut [u8; 4], yv: f32, co: f32, cg: f32, a: f32| {
            let t = yv - floor(cg * 0.5);
            let g = t + cg;
            let bl = t - floor(co * 0.5);
            let r = bl + co;
            *o = [byte(r), byte(g), byte(bl), byte(a)];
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
                    *o = [byte(row_a[x]), byte(row_co[x] + 128.0), byte(row_cg[x] + 128.0), byte(row_y[x])];
                }
            }
        }
    }
    out
}

/// `x.floor()` for finite `x`, without the library call `f32::floor` is on targets without SSE4.1 (it would not
/// vectorise): truncate, then step down when that rounded up. From 2²³ up every `f32` is a whole number already.
fn floor(x: f32) -> f32 {
    if x.abs() >= 8_388_608.0 {
        return x;
    }
    let t = x as i32 as f32;
    if t > x { t - 1.0 } else { t }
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

    #[test]
    fn floor_matches_std() {
        for x in [-300.75f32, -2.5, -2.0, -0.5, -0.0, 0.0, 0.25, 1.0, 1.5, 127.99, 8_388_607.5, -8_388_608.0, 3.0e9] {
            assert_eq!(floor(x), x.floor(), "{x}");
        }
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
