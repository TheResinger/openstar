//! The program's icon: `assets/icon/openstar.ico`, drawn from the `.svg` beside it by `tools/gen_icon.py`. `build.rs` puts
//! the same file into the Windows program, for the file and its shortcuts.

use winit::window::{Icon, WindowAttributes};

static ICO: &[u8] = include_bytes!("../assets/icon/openstar.ico");

/// `attrs` with the icon, for a screen of `scale`.
pub fn on_window(attrs: WindowAttributes, scale: f64) -> WindowAttributes {
    #[cfg(windows)]
    {
        use winit::platform::windows::WindowAttributesExtWindows;
        // The title bar's and the taskbar's.
        let of = |size: f64| icon((size * scale).ceil() as u32);
        attrs.with_window_icon(of(16.0)).with_taskbar_icon(of(32.0))
    }
    #[cfg(not(windows))]
    {
        attrs.with_window_icon(icon((64.0 * scale).ceil() as u32))
    }
}

fn icon(size: u32) -> Option<Icon> {
    let picture = image::load_from_memory(picture(size)?).ok()?.into_rgba8();
    let (width, height) = picture.dimensions();
    Icon::from_rgba(picture.into_raw(), width, height).ok()
}

/// The PNG in the file that is `size` pixels wide, or the next larger one, or the largest.
fn picture(size: u32) -> Option<&'static [u8]> {
    let count = u16::from_le_bytes(ICO.get(4..6)?.try_into().ok()?) as usize;
    let entries = ICO.get(6..6 + 16 * count)?.as_chunks::<16>().0.iter();
    // 0 stands for 256.
    let width = |e: &[u8; 16]| if e[0] == 0 { 256 } else { u32::from(e[0]) };
    let entry = entries.clone().filter(|e| width(e) >= size).min_by_key(|e| width(e)).or_else(|| entries.max_by_key(|e| width(e)))?;
    let number = |at: usize| Some(u32::from_le_bytes(entry.get(at..at + 4)?.try_into().ok()?) as usize);
    let (length, at) = (number(8)?, number(12)?);
    ICO.get(at..at + length)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_has_a_picture_for_each_size() {
        for (asked, given) in [(16, 16), (17, 20), (32, 32), (100, 128), (256, 256), (999, 256)] {
            let p = image::load_from_memory(picture(asked).unwrap()).unwrap();
            assert_eq!((p.width(), p.height()), (given, given));
            assert!(icon(asked).is_some());
        }
    }
}
