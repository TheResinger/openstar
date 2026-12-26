//! What the client's textures are to the GPU (`spec/rules/textures.md`): the file's own mips, in DXT blocks where the
//! client has them so. The files are read off the render thread, for a device that is known by then.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use anyhow::Result;
use ash::vk;
use openstar_vfs::tex::{self, Levels, Texels};

/// Whether textures are made into blocks, and how many of a world texture's largest levels are left out.
static BLOCKS: AtomicBool = AtomicBool::new(true);
static SKIP: AtomicU32 = AtomicU32::new(0);

/// Tell whether the device samples blocks. `OPENSTAR_TEXTURE_BLOCKS=0` has it do without, to compare pictures.
pub fn set_blocks(device_has: bool) {
    let wanted = std::env::var("OPENSTAR_TEXTURE_BLOCKS").map_or(true, |v| v != "0");
    BLOCKS.store(device_has && wanted, Ordering::Relaxed);
    if !(device_has && wanted) {
        log::info!("textures: RGBA8, without blocks");
    }
}

/// How many of the largest levels the textures read from now on go without (`lod.textureLodMin`).
pub fn set_skip(levels: u32) {
    SKIP.store(levels, Ordering::Relaxed);
}

/// The world's texture of a `.tex` file's `bytes`: a model's, the ground's, the water's.
pub fn of_world(bytes: &[u8]) -> Result<Levels> {
    Ok(tex::levels(bytes, SKIP.load(Ordering::Relaxed), BLOCKS.load(Ordering::Relaxed))?)
}

/// The UI's: its one full level, which the client asks for with flag 0x100.
pub fn of_ui(bytes: &[u8]) -> Result<Levels> {
    let mut levels = tex::levels(bytes, 0, BLOCKS.load(Ordering::Relaxed))?;
    levels.levels.truncate(1);
    Ok(levels)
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
