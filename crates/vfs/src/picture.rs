//! `.png`, `.bmp` and `.jpg` images, which user addons may ship as textures. The client has Windows read them
//! (`FUN_1402b7ca0`, WIC), which goes by what is in the file rather than by its name; here the `image` crate does.

use std::io::Cursor;

use image::{ImageFormat, ImageReader, Limits};

use crate::tex::Texture;
use crate::{Result, VfsError};

/// The longest side a texture can have in Direct3D 11.
const MAX_SIDE: u32 = 16384;

/// The picture in `bytes`, whichever of the three formats it is in.
///
/// **PROVISIONAL**: a grey picture comes out grey, where the client's texture has one channel (`R8_UNORM`), as in
/// [`crate::tga::decode`]. Colour profiles are not applied.
pub fn decode(bytes: &[u8]) -> Result<Texture> {
    let err = |detail: String| VfsError::Decompress { what: "picture".into(), detail };
    let format = image::guess_format(bytes).map_err(|e| err(e.to_string()))?;
    if !matches!(format, ImageFormat::Png | ImageFormat::Bmp | ImageFormat::Jpeg) {
        return Err(err(format!("is a {format:?} file")));
    }
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    reader.limits(limits);
    let rgba = reader.decode().map_err(|e| err(e.to_string()))?.into_rgba8();
    let (width, height) = rgba.dimensions();
    if width == 0 || height == 0 {
        return Err(err("has a side of no size".into()));
    }
    Ok(Texture { width, height, rgba: rgba.into_raw() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, RgbaImage};

    const TEXELS: [u8; 16] = [255, 0, 0, 128, 0, 255, 0, 255, 0, 0, 255, 0, 9, 9, 9, 255];

    fn file(format: ImageFormat, picture: DynamicImage) -> Vec<u8> {
        let mut out = Cursor::new(Vec::new());
        picture.write_to(&mut out, format).unwrap();
        out.into_inner()
    }

    fn picture() -> DynamicImage {
        RgbaImage::from_raw(2, 2, TEXELS.to_vec()).unwrap().into()
    }

    #[test]
    fn each_format_is_read_by_what_is_in_it() {
        let png = decode(&file(ImageFormat::Png, picture())).unwrap();
        assert_eq!((png.width, png.height, &png.rgba[..]), (2, 2, &TEXELS[..]));
        let bmp = decode(&file(ImageFormat::Bmp, picture().into_rgb8().into())).unwrap();
        assert_eq!(bmp.rgba, [255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 9, 9, 9, 255]);
        let grey = RgbaImage::from_pixel(8, 8, image::Rgba([90, 90, 90, 255]));
        let jpg = decode(&file(ImageFormat::Jpeg, DynamicImage::from(grey).into_rgb8().into())).unwrap();
        assert_eq!((jpg.width, jpg.height), (8, 8));
        assert!(jpg.rgba.as_chunks::<4>().0.iter().all(|t| t[0].abs_diff(90) < 3 && t[3] == 255));
    }

    #[test]
    fn broken_files_are_refused() {
        assert!(decode(&[]).is_err());
        assert!(decode(b"GIF89a").is_err());
        let png = file(ImageFormat::Png, picture());
        assert!(decode(&png[..png.len() / 2]).is_err());
    }
}
