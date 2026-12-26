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

/// The format the client's table at `0x140ae8120` has for `texels`, RGBA8 in our byte order.
pub fn format(texels: Texels) -> vk::Format {
    match texels {
        Texels::Rgba8 => vk::Format::R8G8B8A8_UNORM,
        Texels::Bc1 => vk::Format::BC1_RGBA_UNORM_BLOCK,
        Texels::Bc2 => vk::Format::BC2_UNORM_BLOCK,
        Texels::Bc3 => vk::Format::BC3_UNORM_BLOCK,
    }
}
