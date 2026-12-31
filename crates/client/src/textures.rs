//! What the client's textures are to the GPU (`spec/rules/textures.md`): the file's own mips, in DXT blocks where the
//! client has them so. The files are read off the render thread, some of a world's before there is a device: what comes in
//! blocks to one that has none is unpacked as it is uploaded ([`for_device`]).

use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use anyhow::Result;
use ash::vk;
use openstar_vfs::tex::{self, Levels, Texels, Texture};
use openstar_vfs::{dds, picture, tga};

/// Whether the device samples blocks, and how many of a world texture's largest levels are left out.
static BLOCKS: AtomicBool = AtomicBool::new(true);
static SKIP: AtomicU32 = AtomicU32::new(0);

/// Tell whether the device samples blocks.
pub fn set_blocks(device_has: bool) {
    BLOCKS.store(device_has, Ordering::Relaxed);
    if !blocks() {
        log::info!("textures: RGBA8, without blocks");
    }
}

/// Whether textures are made into blocks: `OPENSTAR_TEXTURE_BLOCKS=0` has the client do without, to compare pictures.
fn blocks() -> bool {
    static WANTED: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| std::env::var("OPENSTAR_TEXTURE_BLOCKS").map_or(true, |v| v != "0"));
    *WANTED && BLOCKS.load(Ordering::Relaxed)
}

/// `texture` as the device can have it.
pub fn for_device(texture: &Levels) -> Cow<'_, Levels> {
    if blocks() { Cow::Borrowed(texture) } else { unpacked(texture) }
}

fn unpacked(texture: &Levels) -> Cow<'_, Levels> {
    let format = match texture.texels {
        Texels::Rgba8 => return Cow::Borrowed(texture),
        Texels::Bc1 => 13,
        Texels::Bc2 => 14,
        Texels::Bc3 => 15,
    };
    let side = |whole: u32, mip: usize| (whole >> mip).max(1) as usize;
    let of = |(mip, level): (usize, &Vec<u8>)| {
        tex::decode_blocks(level, side(texture.width, mip), side(texture.height, mip), format)
    };
    let levels = texture.levels.iter().enumerate().map(of).collect();
    Cow::Owned(Levels { texels: Texels::Rgba8, levels, ..*texture })
}

/// How many of the largest levels the textures read from now on go without (`lod.textureLodMin`).
pub fn set_skip(levels: u32) {
    SKIP.store(levels, Ordering::Relaxed);
}

/// The world's texture of a `.tex` file's `bytes`: a model's, the ground's, the water's.
pub fn of_world(bytes: &[u8]) -> Result<Levels> {
    Ok(tex::levels(bytes, SKIP.load(Ordering::Relaxed), blocks())?)
}

/// The UI's of the file `path`, by its extension: its one full level, which the client asks for with flag 0x100.
pub fn of_ui(path: &str, bytes: &[u8]) -> Result<Levels> {
    if !is_tex(path) {
        let Texture { width, height, rgba } = picture(path, bytes)?;
        return Ok(Levels { width, height, texels: Texels::Rgba8, levels: vec![rgba] });
    }
    let mut levels = tex::levels(bytes, 0, blocks())?;
    levels.levels.truncate(1);
    Ok(levels)
}

fn is_tex(path: &str) -> bool {
    path.to_ascii_lowercase().ends_with(".tex")
}

/// The texels of the UI's texture in the file `path`.
pub fn picture(path: &str, bytes: &[u8]) -> Result<Texture> {
    match path.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase()).as_deref() {
        Some("tex") => Ok(tex::decode(bytes)?),
        Some("tga") => Ok(tga::decode(bytes)?),
        Some("dds") => Ok(dds::decode(bytes)?),
        Some("png" | "bmp" | "jpg" | "jpeg") => Ok(picture::decode(bytes)?),
        // The client reads no others either (`FUN_1402aebb0`).
        _ => anyhow::bail!("not a kind of picture the client reads"),
    }
}

/// How many metres a pixel covers a metre away, in a picture `height` pixels high (`FUN_14036e3a0`).
pub fn pixel(fov_y: f32, height: f32) -> f32 {
    2.0 * (fov_y * 0.5).tan() / height.max(1.0)
}

/// How many metres of a model `scale` times its size a pixel covers whose sphere is `radius` large and `distance` away
/// (`FUN_14036dc40`): from the sphere's near side, which counts in steps of an eighth so that not every move is a change, and
/// no nearer than `near`.
pub fn metres_per_pixel(distance: f32, radius: f32, near: f32, scale: f32, pixel: f32) -> f32 {
    let off = f32::from_bits((distance - radius).to_bits() & 0xFFF0_0000).max(near);
    off / scale * pixel
}

/// `lod.textureLodMin` as it was last set.
pub fn skip() -> u32 {
    SKIP.load(Ordering::Relaxed)
}

/// The format the client's table at `0x140ae8120` has for `texels`, RGBA8 in our byte order.
pub fn format(texels: Texels) -> vk::Format {
    match texels {
        Texels::Rgba8 => vk::Format::R8G8B8A8_UNORM,
        Texels::Bc1 => vk::Format::BC1_RGBA_UNORM_BLOCK,
        Texels::Bc2 => vk::Format::BC2_UNORM_BLOCK,
        Texels::Bc3 => vk::Format::BC3_UNORM_BLOCK,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_are_unpacked_with_their_mips() {
        // 8 x 4 of one red block repeated, and its next two mips.
        let red = [0x00, 0xF8, 0, 0, 0, 0, 0, 0];
        let levels = vec![red.repeat(2), red.to_vec(), red.to_vec()];
        let texture = Levels { width: 8, height: 4, texels: Texels::Bc1, levels };
        let plain = unpacked(&texture);
        assert_eq!((plain.width, plain.height, plain.texels), (8, 4, Texels::Rgba8));
        assert_eq!(plain.levels.iter().map(Vec::len).collect::<Vec<_>>(), [8 * 4 * 4, 4 * 2 * 4, 2 * 4]);
        assert!(plain.levels.iter().flat_map(|l| l.as_chunks::<4>().0).all(|t| *t == [255, 0, 0, 255]));
    }

    #[test]
    fn a_pixel_covers_more_the_further_off() {
        // 90 degrees over 1000 pixels: 2 mm a metre away.
        let pixel = pixel(std::f32::consts::FRAC_PI_2, 1000.0);
        assert!((pixel - 0.002).abs() < 1e-6);
        let at = |distance, scale| metres_per_pixel(distance, 2.0, 0.25, scale, pixel) / pixel;
        assert_eq!([at(10.0, 1.0), at(10.0, 2.0)], [8.0, 4.0]);
        // 8 and 8.9 m are one step, 9 the next; inside its sphere it is as near as can be.
        assert_eq!([at(10.9, 1.0), at(11.0, 1.0), at(1.0, 1.0)], [8.0, 9.0, 0.25]);
    }
}
