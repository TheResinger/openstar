//! What only macOS needs.

use anyhow::{Context, Result};

/// Loads Vulkan, which is no part of macOS: MoltenVK, which makes Metal calls of it, itself or behind Vulkan's loader.
///
/// An app brings its own in `Contents/Frameworks`. Without one it is the loader where the system looks for libraries, then
/// where Homebrew puts it, which the system does not look through.
pub fn load_vulkan() -> Result<ash::Entry> {
    let exe = std::env::current_exe().ok();
    let own = exe.and_then(|exe| Some(exe.parent()?.parent()?.join("Frameworks/libMoltenVK.dylib")));
    if let Some(own) = own.filter(|own| own.is_file()) {
        // SAFETY: a Vulkan library, which runs nothing of note as it is loaded; so are those below.
        return unsafe { ash::Entry::load_from(&own) }.with_context(|| format!("load {}", own.display()));
    }
    unsafe { ash::Entry::load() }
        .or_else(|_| unsafe { ash::Entry::load_from("/opt/homebrew/lib/libvulkan.1.dylib") })
        .context("load Vulkan (to install it: brew install vulkan-loader molten-vk)")
}
