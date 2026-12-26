//! WildStar `.tex` texture decoder.
//!
//! A `.tex` is a `GFX`-signed container (magic bytes `GFX\0`, little-endian
//! `0x00474658`), version 3, with a fixed 112-byte header followed by mip
//! levels stored **smallest-first** (so the full-resolution image is last).
//!
//! Two storage modes exist. Mode 0 is "raw": uncompressed BGRA/16-bit/luminance
//! or DXT1/3/5 block compression. Mode 1 is a bespoke JPEG-like DCT codec used
//! for most in-world colour and normal maps; it is handled in [`crate::tex_dct`].
//! Both are decoded here to full-resolution RGBA8 ([`decode`]), or made into what the client gives the GPU, stored mips and
//! DXT blocks ([`levels`]).
//!
//! Verified against real data: the archives' textures decode and render as
//! the real client shows them (`ARCHITECTURE.md`).

use crate::{bc3, tex_dct, Result, VfsError};

const MAGIC: u32 = 0x0047_4658; // "GFX\0"
const VERSION: u32 = 3;
const DATA_START: usize = 112;

/// A decoded, full-resolution image: tightly packed RGBA8, row-major, top-left
/// origin, `width * height * 4` bytes.
#[derive(Debug, Clone)]
pub struct Texture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

struct FormatDesc {
    width_add: u32,
    width_shift: u32,
    height_add: u32,
    height_shift: u32,
    bytes_per_block: u32,
}

/// Raw-storage format descriptors, indexed by the header's format field. Only
/// the entries this decoder supports are filled in; others are `None`.
fn format_desc(index: u32) -> Option<FormatDesc> {
    let d = |bpb| FormatDesc {
        width_add: 0,
        width_shift: 0,
        height_add: 0,
        height_shift: 0,
        bytes_per_block: bpb,
    };
    let dxt = |bpb| FormatDesc {
        width_add: 3,
        width_shift: 2,
        height_add: 3,
        height_shift: 2,
        bytes_per_block: bpb,
    };
    Some(match index {
        0 | 1 => d(4),             // BGRA8888 / BGRX8888
        2..=5 => d(2),     // RGB565 / ARGB1555 / XRGB1555 / ARGB4444
        6 => d(1),                 // L8
        13 => dxt(8),              // DXT1 (BC1)
        14 | 15 => dxt(16),        // DXT3 (BC2) / DXT5 (BC3)
        _ => return None,
    })
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn level_size(f: &FormatDesc, width: u32, height: u32) -> usize {
    let w = width.max(1);
    let h = height.max(1);
    let row = (f.bytes_per_block as u64 * (((w + f.width_add) >> f.width_shift) as u64) + 3) & !3;
    (row * (((h + f.height_add) >> f.height_shift) as u64)) as usize
}

/// Whether a `.tex` is stored as raw single-channel luminance (format 6, `L8`).
/// The client uploads L8 as a one-channel GPU texture (`R8_UNORM`), so shaders
/// see `(l, 0, 0, 1)` where [`decode`] yields `(l, l, l, 255)`; callers that
/// emulate a shader reading more than red need to know.
pub fn is_luminance8(bytes: &[u8]) -> bool {
    bytes.len() >= DATA_START
        && u32_at(bytes, 0) == MAGIC
        && u32_at(bytes, 0x20) == 0 // raw storage
        && u32_at(bytes, 0x1C) == 6
}

/// Whether a `.tex` is stored in the DCT codec.
pub fn is_dct(bytes: &[u8]) -> bool {
    bytes.len() >= DATA_START && u32_at(bytes, 0) == MAGIC && u32_at(bytes, 0x20) == 1
}

/// A `.tex`'s full-resolution width and height from its header, without
/// decoding; `None` when the header is not a `.tex` one.
pub fn dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < DATA_START || u32_at(bytes, 0) != MAGIC || u32_at(bytes, 4) != VERSION {
        return None;
    }
    let (width, height) = (u32_at(bytes, 0x08), u32_at(bytes, 0x0C));
    (width > 0 && height > 0).then_some((width, height))
}

/// The most levels a `.tex` has (the size table of the header has room for as many).
const MAX_LEVELS: u32 = 12;

/// The header's fields of a 2D `.tex`, and where its levels lie.
struct Header {
    width: u32,
    height: u32,
    /// Raw storage's format. The client leaves 0 in the DCT codec's place for one.
    format: u32,
    /// Stored in the DCT codec, with these pixel mode and channel parameters.
    codec: Option<Codec>,
    /// Field `+0x68` is [`KEEP_RGBA8`]: a picture of the DCT codec that is not to be made into blocks.
    keep_rgba8: bool,
    /// The bytes of each level, the largest first.
    levels: Vec<std::ops::Range<usize>>,
}

struct Codec {
    pixel_mode: u32,
    quality: [u8; 4],
    is_constant: [bool; 4],
    constant_value: [u8; 4],
}

/// The format field `+0x68` asks for, through the table at `0x140ae6390`: 1 is RGBA8, 2 DXT5, 0 leaves it to the client. Of
/// the archives' 43,445 textures in the DCT codec 196 have 1, skies and store cards for the most part, and none 2.
const KEEP_RGBA8: u32 = 1;

fn err(detail: &str) -> VfsError {
    VfsError::Decompress { what: "tex".into(), detail: detail.into() }
}

impl Header {
    fn parse(bytes: &[u8]) -> Result<Header> {
        if bytes.len() < DATA_START {
            return Err(err("shorter than a GFX header"));
        }
        if u32_at(bytes, 0) != MAGIC {
            return Err(err("missing GFX signature"));
        }
        if u32_at(bytes, 4) != VERSION {
            return Err(err("unsupported GFX version"));
        }
        let [width, height, depth, faces, mips, format, storage] =
            [0x08, 0x0C, 0x10, 0x14, 0x18, 0x1C, 0x20].map(|at| u32_at(bytes, at));
        if width == 0 || height == 0 || mips == 0 || mips > MAX_LEVELS {
            return Err(err("implausible dimensions"));
        }
        if depth != 1 || faces != 1 {
            return Err(err("only 2D textures (depth/faces == 1) are supported"));
        }
        // The size of level `mip`: an explicit table in the DCT codec, else what the format makes of it.
        let (codec, size): (_, Box<dyn Fn(u32) -> usize>) = match storage {
            0 => {
                let f = format_desc(format).ok_or_else(|| err("unsupported raw format index"))?;
                (None, Box::new(move |mip| level_size(&f, width >> mip, height >> mip)))
            }
            1 => {
                // Four (quality, constant flag, constant value) triples.
                let channel = |field: usize| std::array::from_fn(|c| bytes[0x28 + field + c * 3]);
                let codec = Codec {
                    pixel_mode: u32_at(bytes, 0x24),
                    quality: channel(0),
                    is_constant: channel(1).map(|b: u8| b != 0),
                    constant_value: channel(2),
                };
                (Some(codec), Box::new(move |mip| u32_at(bytes, 0x38 + 4 * (mips - 1 - mip) as usize) as usize))
            }
            _ => return Err(err("unknown storage mode")),
        };
        // Levels are stored smallest first.
        let mut levels = Vec::with_capacity(mips as usize);
        let mut start = DATA_START;
        for mip in (0..mips).rev() {
            let end = start.checked_add(size(mip)).ok_or_else(|| err("level offsets overflow"))?;
            levels.push(start..end);
            start = end;
        }
        if start > bytes.len() {
            return Err(err("level data runs past the end of the file"));
        }
        levels.reverse();
        Ok(Header { width, height, format, codec, keep_rgba8: u32_at(bytes, 0x68) == KEEP_RGBA8, levels })
    }

    /// Width and height of level `mip`.
    fn size(&self, mip: usize) -> (usize, usize) {
        ((self.width >> mip).max(1) as usize, (self.height >> mip).max(1) as usize)
    }

    /// Level `mip` decoded to RGBA8, `width` × `height` texels of it.
    fn decode_level(&self, bytes: &[u8], mip: usize, width: usize, height: usize) -> Vec<u8> {
        let range = self.levels[mip].clone();
        match &self.codec {
            Some(c) => tex_dct::decode_level(
                bytes, range.start, range.len(), width, height, c.pixel_mode, c.quality, c.is_constant, c.constant_value,
            ),
            None => {
                let mut rgba = vec![0u8; width * height * 4];
                decode_level(&bytes[range], width, height, self.format, &mut rgba);
                rgba
            }
        }
    }
}

/// Decode a `.tex`'s full-resolution image to RGBA8.
///
/// Pixel mode 1 (normal maps) is returned as stored, the way the client
/// uploads it: `ModelPS` samples it raw (`t4.yzxw`), rebuilds the normal
/// from A (x) and G (y) itself, and reads R and B as the layer's mask
/// channels (see `m3::CHANNEL_SOURCE_SELECTORS`). Repacking it into an
/// RGB normal, as a viewer would, overwrote those masks.
pub fn decode(bytes: &[u8]) -> Result<Texture> {
    let header = Header::parse(bytes)?;
    let (width, height) = header.size(0);
    Ok(Texture { width: header.width, height: header.height, rgba: header.decode_level(bytes, 0, width, height) })
}

/// How the texels of [`Levels`] are laid out, all tightly packed and top-left first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Texels {
    Rgba8,
    /// DXT1, DXT3 and DXT5: blocks of 4 × 4 texels.
    Bc1,
    Bc2,
    Bc3,
}

impl Texels {
    /// The bytes of a level of `width` × `height` texels.
    pub fn level_bytes(self, width: u32, height: u32) -> usize {
        let blocks = || width.max(1).div_ceil(4) as usize * height.max(1).div_ceil(4) as usize;
        match self {
            Texels::Rgba8 => width.max(1) as usize * height.max(1) as usize * 4,
            Texels::Bc1 => blocks() * 8,
            Texels::Bc2 | Texels::Bc3 => blocks() * 16,
        }
    }
}

/// A texture as the GPU is to have it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Levels {
    /// The size of the first level.
    pub width: u32,
    pub height: u32,
    pub texels: Texels,
    /// The stored mips, each half the one before.
    pub levels: Vec<Vec<u8>>,
}

impl Levels {
    pub fn bytes(&self) -> usize {
        self.levels.iter().map(Vec::len).sum()
    }
}

/// A `.tex` as the client gives it to the GPU (`spec/rules/textures.md` §2 to §4): with its stored mips, less the `skip`
/// largest; blocks as stored, and a picture of the DCT codec as DXT5, unless the file or its size says otherwise. Without
/// `blocks` every texture comes out as RGBA8.
///
/// **PROVISIONAL**: 16-bit and L8 texels, which the client uploads as they are, come out as RGBA8 too, an L8 one grey
/// where the client's shaders read `(l, 0, 0, 1)`.
pub fn levels(bytes: &[u8], skip: u32, blocks: bool) -> Result<Levels> {
    let header = Header::parse(bytes)?;
    let Form { first, texels, encode } = Form::of(&header, skip, blocks);
    let (width, height) = header.size(first);
    let levels = (first..header.levels.len()).map(|mip| {
        let (w, h) = header.size(mip);
        match texels {
            Texels::Rgba8 => header.decode_level(bytes, mip, w, h),
            // The codec's own blocks are larger, so what lies past a small level's edge is there too.
            Texels::Bc3 if encode => {
                let (w, h) = (w.next_multiple_of(4), h.next_multiple_of(4));
                bc3::encode(&header.decode_level(bytes, mip, w, h), w, h)
            }
            _ => bytes[header.levels[mip].clone()].to_vec(),
        }
    });
    Ok(Levels { width: width as u32, height: height as u32, texels, levels: levels.collect() })
}

/// How the texels of the [`levels`] a texture would come out with are laid out, and the bytes of each, from its header
/// alone.
pub fn level_bytes(bytes: &[u8], skip: u32, blocks: bool) -> Result<(Texels, Vec<usize>)> {
    let header = Header::parse(bytes)?;
    let Form { first, texels, .. } = Form::of(&header, skip, blocks);
    let of = |mip| texels.level_bytes(header.width >> mip, header.height >> mip);
    Ok((texels, (first..header.levels.len()).map(of).collect()))
}

/// The largest level of a texture of `count` the client has while it is seen from as far as this and no nearer
/// (`FUN_1402887a0`). `side` is its longer side in texels, `per_pixel` how much of it a pixel spans (0 to 1 is the whole
/// texture), `least` and `bias` `lod.textureLodMin` and `lod.texLodBias`.
pub fn level_of(side: u32, per_pixel: f32, least: u32, bias: f32, count: usize) -> usize {
    let level = ((side as f32 * per_pixel).log2() + bias).max(least as f32);
    if level < 1.0 { 0 } else { (level as usize).min(count.saturating_sub(1)) }
}

/// What [`levels`] makes of a texture.
struct Form {
    /// The largest level taken.
    first: usize,
    texels: Texels,
    /// The blocks are to be made.
    encode: bool,
}

impl Form {
    fn of(header: &Header, skip: u32, blocks: bool) -> Form {
        let stored = match (header.codec.is_none(), header.format) {
            (true, 13) => Texels::Bc1,
            (true, 14) => Texels::Bc2,
            (true, 15) => Texels::Bc3,
            _ => Texels::Rgba8,
        };
        let last = header.levels.len() as u32 - 1;
        // The first level of a texture stored in blocks stays a whole number of them.
        let blocks_evenly = (header.width / 4).trailing_zeros().min((header.height / 4).trailing_zeros());
        let whole = if stored == Texels::Rgba8 { last } else { blocks_evenly };
        let first = skip.min(last).min(whole) as usize;
        let (width, height) = header.size(first);
        let whole_blocks = width.is_multiple_of(4) && height.is_multiple_of(4);
        let encode = header.codec.is_some() && !header.keep_rgba8 && whole_blocks;
        let texels = match stored {
            _ if !blocks => Texels::Rgba8,
            Texels::Rgba8 if encode => Texels::Bc3,
            stored => stored,
        };
        Form { first, texels, encode }
    }
}

/// Decode each face of a texture at full resolution: the six of a cube (+x, -x, +y, -y, +z, -z), or the one of any other
/// ([`decode`]). A cube keeps its faces together level by level, the smallest first: read so, the faces of the shipped
/// light masks are whole pictures.
pub fn decode_faces(bytes: &[u8]) -> Result<Vec<Texture>> {
    if bytes.len() < DATA_START || u32_at(bytes, 0) != MAGIC || u32_at(bytes, 0x14) == 1 {
        return Ok(vec![decode(bytes)?]);
    }
    let [version, width, height, depth, faces] = [0x04, 0x08, 0x0C, 0x10, 0x14].map(|at| u32_at(bytes, at));
    if version != VERSION || faces != 6 || depth != 1 || u32_at(bytes, 0x20) != 0 {
        return Err(err("not a cube of six raw faces"));
    }
    if width == 0 || height == 0 || width > 4096 || height > 4096 {
        return Err(err("implausible dimensions"));
    }
    let format = u32_at(bytes, 0x1C);
    let desc = format_desc(format).ok_or_else(|| err("unsupported raw format index"))?;
    let size = level_size(&desc, width, height);
    let start = bytes.len().checked_sub(6 * size).filter(|&s| s >= DATA_START);
    let start = start.ok_or_else(|| err("the faces run past the end of the file"))?;
    let face = |data: &[u8]| {
        let mut rgba = vec![0u8; width as usize * height as usize * 4];
        decode_level(data, width as usize, height as usize, format, &mut rgba);
        Texture { width, height, rgba }
    };
    Ok(bytes[start..].chunks_exact(size).map(face).collect())
}

/// A full-resolution image of four 16-bit floats per texel (format 18), kept
/// as raw IEEE half bit patterns, row-major, top-left origin.
#[derive(Debug, Clone)]
pub struct HalfTexture {
    pub width: u32,
    pub height: u32,
    pub texels: Vec<[u16; 4]>,
}

/// Raw format 18: four half floats (`R16G16B16A16_FLOAT`, 8 bytes a texel).
/// The client's lighting tables `Art\Dev\MaterialConstant` and
/// `Art\Dev\MaterialData` use it (verified against the files: 8 bytes per
/// texel with no padding, one mip, values that read as sensible halves).
const FORMAT_HALF4: u32 = 18;

/// Decode a raw format-18 `.tex` (four half floats per texel) at full
/// resolution, keeping the half bit patterns.
pub fn decode_half4(bytes: &[u8]) -> Result<HalfTexture> {
    if bytes.len() < DATA_START || u32_at(bytes, 0) != MAGIC || u32_at(bytes, 4) != VERSION {
        return Err(err("not a GFX v3 texture"));
    }
    let (width, height) = (u32_at(bytes, 0x08), u32_at(bytes, 0x0C));
    let (depth, faces, mips) = (u32_at(bytes, 0x10), u32_at(bytes, 0x14), u32_at(bytes, 0x18));
    if u32_at(bytes, 0x1C) != FORMAT_HALF4 || u32_at(bytes, 0x20) != 0 {
        return Err(err("not a raw four-half-float texture"));
    }
    if width == 0 || height == 0 || mips == 0 || mips > 12 || depth != 1 || faces != 1 {
        return Err(err("implausible dimensions"));
    }
    // Mips are stored smallest-first; the full-resolution level is last.
    let level = |mip: u32| 8 * (width >> mip).max(1) as usize * (height >> mip).max(1) as usize;
    let start = DATA_START + (1..mips).map(level).sum::<usize>();
    let data = bytes
        .get(start..start + level(0))
        .ok_or_else(|| err("level data runs past the end of the file"))?;
    let texels = data
        .as_chunks::<8>()
        .0
        .iter()
        .map(|t| std::array::from_fn(|c| u16::from_le_bytes([t[2 * c], t[2 * c + 1]])))
        .collect();
    Ok(HalfTexture { width, height, texels })
}

/// Decode raw block-compressed data (`format` 13 DXT1, 14 DXT3, 15 DXT5,
/// as in a `.tex` header) of a `width` × `height` image to RGBA8, as stored
/// in terrain cells (`area::TerrainCell::blend_map`). Missing blocks decode
/// as zero.
pub fn decode_blocks(src: &[u8], width: usize, height: usize, format: u32) -> Vec<u8> {
    let mut rgba = vec![0u8; width * height * 4];
    if matches!(format, 13..=15) {
        decode_level(src, width, height, format, &mut rgba);
    }
    rgba
}

fn decode_level(src: &[u8], width: usize, height: usize, format: u32, rgba: &mut [u8]) {
    match format {
        0 => linear32(src, width, height, rgba, true),
        1 => linear32(src, width, height, rgba, false),
        2 => linear16(src, width, height, rgba, rgb565),
        3 => linear16(src, width, height, rgba, argb1555),
        4 => linear16(src, width, height, rgba, xrgb1555),
        5 => linear16(src, width, height, rgba, argb4444),
        6 => luminance8(src, width, height, rgba),
        13 => blocks(src, width, height, rgba, 8, decode_bc1),
        14 => blocks(src, width, height, rgba, 16, decode_bc2),
        15 => blocks(src, width, height, rgba, 16, decode_bc3),
        _ => {}
    }
}

fn stride(bytes_per_pixel: usize, width: usize) -> usize {
    (bytes_per_pixel * width + 3) & !3
}

fn linear32(src: &[u8], width: usize, height: usize, rgba: &mut [u8], use_alpha: bool) {
    let row_stride = stride(4, width);
    for y in 0..height {
        let row = y * row_stride;
        for x in 0..width {
            let s = row + x * 4;
            let d = (y * width + x) * 4;
            if s + 3 >= src.len() {
                return;
            }
            rgba[d] = src[s + 2]; // B->R
            rgba[d + 1] = src[s + 1]; // G
            rgba[d + 2] = src[s]; // R->B  (source is BGRA)
            rgba[d + 3] = if use_alpha { src[s + 3] } else { 255 };
        }
    }
}

fn linear16(src: &[u8], width: usize, height: usize, rgba: &mut [u8], decode: fn(u16) -> [u8; 4]) {
    let row_stride = stride(2, width);
    for y in 0..height {
        let row = y * row_stride;
        for x in 0..width {
            let s = row + x * 2;
            let d = (y * width + x) * 4;
            if s + 1 >= src.len() {
                return;
            }
            let px = decode(u16::from_le_bytes([src[s], src[s + 1]]));
            rgba[d..d + 4].copy_from_slice(&px);
        }
    }
}

fn luminance8(src: &[u8], width: usize, height: usize, rgba: &mut [u8]) {
    let row_stride = stride(1, width);
    for y in 0..height {
        let row = y * row_stride;
        for x in 0..width {
            let s = row + x;
            let d = (y * width + x) * 4;
            if s >= src.len() {
                return;
            }
            rgba[d] = src[s];
            rgba[d + 1] = src[s];
            rgba[d + 2] = src[s];
            rgba[d + 3] = 255;
        }
    }
}

fn expand4(v: u16) -> u8 {
    (v * 17) as u8
}
fn expand5(v: u16) -> u8 {
    ((v << 3) | (v >> 2)) as u8
}
fn expand6(v: u16) -> u8 {
    ((v << 2) | (v >> 4)) as u8
}

fn rgb565(c: u16) -> [u8; 4] {
    [expand5((c >> 11) & 0x1F), expand6((c >> 5) & 0x3F), expand5(c & 0x1F), 255]
}
fn argb1555(c: u16) -> [u8; 4] {
    [
        expand5((c >> 10) & 0x1F),
        expand5((c >> 5) & 0x1F),
        expand5(c & 0x1F),
        if c & 0x8000 != 0 { 255 } else { 0 },
    ]
}
fn xrgb1555(c: u16) -> [u8; 4] {
    [expand5((c >> 10) & 0x1F), expand5((c >> 5) & 0x1F), expand5(c & 0x1F), 255]
}
fn argb4444(c: u16) -> [u8; 4] {
    [
        expand4((c >> 8) & 0xF),
        expand4((c >> 4) & 0xF),
        expand4(c & 0xF),
        expand4((c >> 12) & 0xF),
    ]
}

fn blocks(
    src: &[u8],
    width: usize,
    height: usize,
    rgba: &mut [u8],
    block_bytes: usize,
    decoder: fn(&[u8], &mut [u8; 64]),
) {
    let blocks_w = width.div_ceil(4);
    let blocks_h = height.div_ceil(4);
    let row_stride = (block_bytes * blocks_w + 3) & !3;
    let mut block = [0u8; 64];

    for by in 0..blocks_h {
        for bx in 0..blocks_w {
            let at = by * row_stride + bx * block_bytes;
            if at + block_bytes > src.len() {
                return;
            }
            decoder(&src[at..at + block_bytes], &mut block);

            for py in 0..4 {
                let y = by * 4 + py;
                if y >= height {
                    break;
                }
                for px in 0..4 {
                    let x = bx * 4 + px;
                    if x >= width {
                        break;
                    }
                    let s = (py * 4 + px) * 4;
                    let d = (y * width + x) * 4;
                    rgba[d..d + 4].copy_from_slice(&block[s..s + 4]);
                }
            }
        }
    }
}

/// Decode a BC colour block (the 8 bytes at `blk`) into the 16 RGBA texels of
/// `block`. `punch_through` selects BC1's 1-bit-alpha mode when `c0 <= c1`.
fn colour_block(blk: &[u8], block: &mut [u8; 64], punch_through: bool) {
    let c0 = u16::from_le_bytes([blk[0], blk[1]]);
    let c1 = u16::from_le_bytes([blk[2], blk[3]]);
    let bits = u32::from_le_bytes([blk[4], blk[5], blk[6], blk[7]]);

    let p0 = rgb565(c0);
    let p1 = rgb565(c1);
    let mut r = [p0[0], p1[0], 0, 0];
    let mut g = [p0[1], p1[1], 0, 0];
    let mut b = [p0[2], p1[2], 0, 0];
    let mut a = [255u8; 4];

    if c0 > c1 || !punch_through {
        r[2] = ((2 * r[0] as u16 + r[1] as u16) / 3) as u8;
        g[2] = ((2 * g[0] as u16 + g[1] as u16) / 3) as u8;
        b[2] = ((2 * b[0] as u16 + b[1] as u16) / 3) as u8;
        r[3] = ((r[0] as u16 + 2 * r[1] as u16) / 3) as u8;
        g[3] = ((g[0] as u16 + 2 * g[1] as u16) / 3) as u8;
        b[3] = ((b[0] as u16 + 2 * b[1] as u16) / 3) as u8;
    } else {
        r[2] = ((r[0] as u16 + r[1] as u16) / 2) as u8;
        g[2] = ((g[0] as u16 + g[1] as u16) / 2) as u8;
        b[2] = ((b[0] as u16 + b[1] as u16) / 2) as u8;
        r[3] = 0;
        g[3] = 0;
        b[3] = 0;
        a[3] = 0;
    }

    for i in 0..16 {
        let code = ((bits >> (i * 2)) & 3) as usize;
        let d = i * 4;
        block[d] = r[code];
        block[d + 1] = g[code];
        block[d + 2] = b[code];
        block[d + 3] = a[code];
    }
}

fn decode_bc1(blk: &[u8], block: &mut [u8; 64]) {
    colour_block(blk, block, true);
}

fn decode_bc2(blk: &[u8], block: &mut [u8; 64]) {
    colour_block(&blk[8..16], block, false);
    for i in 0..16 {
        let nibble = blk[i >> 1];
        let value = if i & 1 == 0 { nibble & 0xF } else { nibble >> 4 };
        block[i * 4 + 3] = expand4(value as u16);
    }
}

fn decode_bc3(blk: &[u8], block: &mut [u8; 64]) {
    colour_block(&blk[8..16], block, false);

    let mut alpha = [0u8; 8];
    alpha[0] = blk[0];
    alpha[1] = blk[1];
    if alpha[0] > alpha[1] {
        for i in 1..7 {
            alpha[i + 1] = (((7 - i) as u16 * alpha[0] as u16 + i as u16 * alpha[1] as u16) / 7) as u8;
        }
    } else {
        for i in 1..5 {
            alpha[i + 1] = (((5 - i) as u16 * alpha[0] as u16 + i as u16 * alpha[1] as u16) / 5) as u8;
        }
        alpha[6] = 0;
        alpha[7] = 255;
    }

    let mut codes: u64 = 0;
    for i in 0..6 {
        codes |= (blk[2 + i] as u64) << (i * 8);
    }
    for i in 0..16 {
        block[i * 4 + 3] = alpha[((codes >> (i * 3)) & 7) as usize];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dimensions_reads_the_header_only() {
        assert_eq!(dimensions(&header(640, 360, 13)), Some((640, 360)));
        assert_eq!(dimensions(&header(640, 360, 13)[..50]), None);
        assert_eq!(dimensions(&header(0, 360, 13)), None);
    }

    fn header(width: u32, height: u32, format: u32) -> Vec<u8> {
        let mut h = vec![0u8; DATA_START];
        h[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        h[4..8].copy_from_slice(&VERSION.to_le_bytes());
        h[0x08..0x0C].copy_from_slice(&width.to_le_bytes());
        h[0x0C..0x10].copy_from_slice(&height.to_le_bytes());
        h[0x10..0x14].copy_from_slice(&1u32.to_le_bytes()); // depth
        h[0x14..0x18].copy_from_slice(&1u32.to_le_bytes()); // faces
        h[0x18..0x1C].copy_from_slice(&1u32.to_le_bytes()); // mips
        h[0x1C..0x20].copy_from_slice(&format.to_le_bytes());
        h[0x20..0x24].copy_from_slice(&0u32.to_le_bytes()); // storage mode 0
        h[0x24..0x28].copy_from_slice(&0u32.to_le_bytes()); // pixel mode 0
        h
    }

    #[test]
    fn decodes_bgra8888_with_channel_swap() {
        let mut bytes = header(1, 1, 0);
        bytes.extend_from_slice(&[0x10, 0x20, 0x30, 0x40]); // B,G,R,A
        let tex = decode(&bytes).unwrap();
        assert_eq!((tex.width, tex.height), (1, 1));
        assert_eq!(tex.rgba, vec![0x30, 0x20, 0x10, 0x40]); // R,G,B,A
    }

    #[test]
    fn decodes_half4_full_resolution_level() {
        // 2×1 with two mips: the 1×1 level comes first, then the full level.
        let mut bytes = header(2, 1, FORMAT_HALF4);
        bytes[0x18..0x1C].copy_from_slice(&2u32.to_le_bytes());
        bytes.extend_from_slice(&[0xAA; 8]); // mip 1
        for h in [0x3C00u16, 0x3800, 0x0000, 0xC000, 0x3555, 0x0001, 0x7BFF, 0x3C00] {
            bytes.extend_from_slice(&h.to_le_bytes());
        }
        let tex = decode_half4(&bytes).unwrap();
        assert_eq!((tex.width, tex.height), (2, 1));
        assert_eq!(tex.texels, vec![[0x3C00, 0x3800, 0x0000, 0xC000], [0x3555, 0x0001, 0x7BFF, 0x3C00]]);
        assert!(decode_half4(&header(1, 1, 0)).is_err());
    }

    #[test]
    fn bgrx8888_forces_opaque_alpha() {
        let mut bytes = header(1, 1, 1);
        bytes.extend_from_slice(&[1, 2, 3, 0]); // alpha byte ignored
        let tex = decode(&bytes).unwrap();
        assert_eq!(tex.rgba, vec![3, 2, 1, 255]);
    }

    #[test]
    fn decodes_dxt1_solid_block() {
        // c0 = pure red (565), c1 = 0, all texels select colour 0.
        let red565: u16 = 0xF800;
        let mut bytes = header(4, 4, 13);
        bytes.extend_from_slice(&red565.to_le_bytes());
        bytes.extend_from_slice(&0u16.to_le_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes()); // all indices 0
        let tex = decode(&bytes).unwrap();
        assert_eq!((tex.width, tex.height), (4, 4));
        // every texel red, opaque
        for px in tex.rgba.as_chunks::<4>().0 {
            assert_eq!(px, &[255, 0, 0, 255]);
        }
    }

    #[test]
    fn decodes_mode1_constant_image() {
        // Storage mode 1 with every channel flagged constant needs no entropy
        // stream: it should decode to a flat image of the right size.
        let mut bytes = header(8, 8, 0);
        bytes[0x20..0x24].copy_from_slice(&1u32.to_le_bytes()); // storage mode 1
        bytes[0x24..0x28].copy_from_slice(&2u32.to_le_bytes()); // pixel mode 2 (YCoCg, no subsample)
        for c in 0..4 {
            bytes[0x28 + c * 3] = 50; // quality
            bytes[0x29 + c * 3] = 1; // constant
        }
        bytes[0x2A] = 180; // Y
        bytes[0x2A + 3] = 128; // Co
        bytes[0x2A + 6] = 128; // Cg
        bytes[0x2A + 9] = 255; // A
        bytes[0x38..0x3C].copy_from_slice(&0u32.to_le_bytes()); // one mip, zero bytes
        let tex = decode(&bytes).unwrap();
        assert_eq!((tex.width, tex.height), (8, 8));
        for px in tex.rgba.as_chunks::<4>().0 {
            assert_eq!(px[0], px[1]);
            assert_eq!(px[1], px[2]);
            assert_eq!(px[3], 255);
            assert!((px[0] as i32 - 180).abs() <= 1);
        }
    }

    /// A texture of the DCT codec whose channels are all constant, with `mips` levels.
    fn constant(width: u32, height: u32, mips: u32) -> Vec<u8> {
        let mut bytes = header(width, height, 0);
        bytes[0x18..0x1C].copy_from_slice(&mips.to_le_bytes());
        bytes[0x20..0x24].copy_from_slice(&1u32.to_le_bytes()); // storage mode 1
        bytes[0x24..0x28].copy_from_slice(&1u32.to_le_bytes()); // pixel mode 1, a normal map
        for (c, value) in [128, 200, 255, 40].into_iter().enumerate() {
            bytes[0x28 + c * 3..0x2B + c * 3].copy_from_slice(&[75, 1, value]);
        }
        bytes
    }

    #[test]
    fn a_picture_of_the_codec_comes_in_blocks_with_its_mips() {
        let l = levels(&constant(16, 8, 5), 0, true).unwrap();
        assert_eq!((l.width, l.height, l.texels), (16, 8, Texels::Bc3));
        // 16 x 8, 8 x 4, and a block each for 4 x 2, 2 x 1 and 1 x 1.
        assert_eq!(l.levels.iter().map(Vec::len).collect::<Vec<_>>(), [8, 2, 1, 1, 1].map(|blocks| blocks * 16));
        let sizes = l.levels.iter().map(Vec::len).collect();
        assert_eq!(level_bytes(&constant(16, 8, 5), 0, true).unwrap(), (Texels::Bc3, sizes));
        // Alpha is the first channel, red the last; colours keep 5, 6 and 5 bits.
        assert_eq!(decode_blocks(&l.levels[0], 16, 8, 15)[..4], [41, 203, 255, 128]);
        // Without blocks, the same levels as RGBA8.
        let plain = levels(&constant(16, 8, 5), 0, false).unwrap();
        assert_eq!((plain.texels, plain.levels.len(), plain.levels[4].as_slice()), (Texels::Rgba8, 5, &[40, 200, 255, 128][..]));
    }

    #[test]
    fn the_largest_levels_are_left_out() {
        let of = |skip| levels(&constant(16, 8, 5), skip, true).map(|l| (l.width, l.height, l.texels, l.levels.len())).unwrap();
        assert_eq!(of(1), (8, 4, Texels::Bc3, 4));
        // 4 x 2 is no whole number of blocks: the client takes RGBA8 then.
        assert_eq!(of(2), (4, 2, Texels::Rgba8, 3));
        assert_eq!(of(9), (1, 1, Texels::Rgba8, 1));
    }

    #[test]
    fn a_texture_is_had_at_the_level_it_is_seen_at() {
        // A texel a pixel or less takes the largest level, four the third.
        assert_eq!([0.5, 1.0, 1.9, 2.0, 4.0, 1e6].map(|texels| level_of(1024, texels / 1024.0, 0, 0.0, 11)), [0, 0, 0, 1, 2, 10]);
        // The setting holds from the start, the bias adds.
        assert_eq!((level_of(1024, 0.0, 1, 0.0, 11), level_of(1024, 1.0 / 1024.0, 0, 1.0, 11), level_of(4, 0.0, 5, 0.0, 3)), (1, 1, 2));
    }

    #[test]
    fn some_pictures_of_the_codec_stay_rgba8() {
        assert_eq!(levels(&constant(10, 8, 1), 0, true).unwrap().texels, Texels::Rgba8);
        let mut marked = constant(8, 8, 1);
        marked[0x68] = 1;
        assert_eq!(levels(&marked, 0, true).unwrap().texels, Texels::Rgba8);
    }

    #[test]
    fn stored_blocks_are_taken_as_they_are() {
        // 8 x 4 DXT1 with its mips: a block each for 1 x 1, 2 x 1 and 4 x 2, then two.
        let mut bytes = header(8, 4, 13);
        bytes[0x18..0x1C].copy_from_slice(&4u32.to_le_bytes());
        bytes.extend((0..5).flat_map(|block| [block; 8]));
        let l = levels(&bytes, 0, true).unwrap();
        assert_eq!((l.texels, l.levels.len(), &l.levels[0][..], &l.levels[3][..]), (Texels::Bc1, 4, &[[3; 8], [4; 8]].concat()[..], &[0; 8][..]));
        // The next level's 4 x 2 is not whole blocks, so none is left out.
        assert_eq!(levels(&bytes, 1, true).unwrap().width, 8);
    }
}
