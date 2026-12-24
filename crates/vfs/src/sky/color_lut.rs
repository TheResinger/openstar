//! The colour correction of a sky (`spec/rules/post-process.md` §4): a cube of 16 × 16 × 16 colours the graded frame is
//! looked up in, red along x, green along y and blue along z. The client adds up those of the skies in effect by their
//! weights each frame (`CompositeCUBEMapPS`, `FUN_1407ce760`), with the colour itself for the weight left without one.

use super::SkyError;

/// Colours along each side of the cube.
pub const COLOR_LUT_SIZE: usize = 16;
const TEXELS: usize = COLOR_LUT_SIZE * COLOR_LUT_SIZE * COLOR_LUT_SIZE;
/// The size of a `.tex` header, which the colours follow.
const TEX_HEADER: usize = 112;

/// One cube, as RGBA bytes: red varies fastest, then green, then blue.
#[derive(Clone, PartialEq, Eq)]
pub struct ColorLut(Vec<u8>);

impl std::fmt::Debug for ColorLut {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ColorLut")
    }
}

impl ColorLut {
    /// Read the volume texture a sky names: 53 files under `Art\Sky\Lut`, every one 16 a side with one mip level, raw
    /// BGRA. The client refuses one that is not 16 deep (`0x1407d248f`).
    pub fn from_tex(bytes: &[u8]) -> Result<ColorLut, SkyError> {
        let field = |at: usize| super::u32_at(bytes, at);
        let side = COLOR_LUT_SIZE as u32;
        let head = [field(0)?, field(4)?, field(8)?, field(12)?, field(16)?, field(20)?, field(24)?, field(28)?];
        if head != [0x0047_4658, 3, side, side, side, 1, 1, 0] || field(32)? != 0 {
            return Err(SkyError::Malformed("not a raw 16 x 16 x 16 BGRA volume texture".into()));
        }
        let data = bytes
            .get(TEX_HEADER..TEX_HEADER + 4 * TEXELS)
            .ok_or_else(|| SkyError::Malformed("colour cube cut short".into()))?;
        Ok(ColorLut(data.as_chunks::<4>().0.iter().flat_map(|t| [t[2], t[1], t[0], 255]).collect()))
    }

    /// The cube that leaves every colour as it is.
    pub fn identity() -> ColorLut {
        ColorLut::composite(&[])
    }

    /// Each of `luts` by its share ([`super::blend::Blended::color_luts`]) and the colour itself for what they leave,
    /// rounded to bytes as the client's target does.
    pub fn composite(luts: &[(&ColorLut, f32)]) -> ColorLut {
        let identity = (1.0 - luts.iter().map(|l| l.1).sum::<f32>()).max(0.0);
        let last = (COLOR_LUT_SIZE - 1) as f32;
        let mut texels = Vec::with_capacity(4 * TEXELS);
        for i in 0..TEXELS {
            let at = [i, i / COLOR_LUT_SIZE, i / (COLOR_LUT_SIZE * COLOR_LUT_SIZE)].map(|n| n % COLOR_LUT_SIZE);
            for (c, n) in at.into_iter().enumerate() {
                let own = n as f32 / last * identity;
                let sum = luts.iter().fold(own, |sum, (lut, w)| sum + f32::from(lut.0[4 * i + c]) / 255.0 * w);
                texels.push((sum.clamp(0.0, 1.0) * 255.0).round() as u8);
            }
            texels.push(255);
        }
        ColorLut(texels)
    }

    /// Every colour turned to one grey.
    #[cfg(test)]
    pub(super) fn flat(byte: u8) -> ColorLut {
        ColorLut([byte, byte, byte, 255].repeat(TEXELS))
    }

    /// The colours as RGBA bytes, a slice of constant blue after another.
    pub fn rgba(&self) -> &[u8] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tex(texel: impl Fn(usize) -> [u8; 4]) -> Vec<u8> {
        let mut b: Vec<u8> = [0x0047_4658u32, 3, 16, 16, 16, 1, 1].iter().flat_map(|v| v.to_le_bytes()).collect();
        b.resize(TEX_HEADER, 0);
        b.extend((0..TEXELS).flat_map(texel));
        b
    }

    fn at(lut: &ColorLut, r: usize, g: usize, b: usize) -> [u8; 3] {
        let i = 4 * (r + 16 * (g + 16 * b));
        lut.rgba()[i..i + 3].try_into().unwrap()
    }

    #[test]
    fn the_identity_gives_each_colour_back() {
        let id = ColorLut::identity();
        assert_eq!(id.rgba().len(), 4 * TEXELS);
        assert_eq!((at(&id, 0, 0, 0), at(&id, 15, 15, 15)), ([0; 3], [255; 3]));
        assert_eq!(at(&id, 1, 7, 14), [17, 119, 238]);
    }

    #[test]
    fn a_volume_texture_is_read_blue_first() {
        let lut = ColorLut::from_tex(&tex(|i| [(i >> 8) as u8, (i >> 4) as u8 & 15, i as u8 & 15, 0])).unwrap();
        assert_eq!(at(&lut, 3, 5, 9), [3, 5, 9]);
        let mut flat = tex(|_| [0; 4]);
        assert!(ColorLut::from_tex(&flat[..flat.len() - 1]).is_err());
        flat[16] = 1;
        assert!(ColorLut::from_tex(&flat).is_err());
    }

    #[test]
    fn cubes_add_up_by_their_shares() {
        let dark = ColorLut::from_tex(&tex(|_| [0; 4])).unwrap();
        let white = ColorLut::from_tex(&tex(|_| [255; 4])).unwrap();
        assert_eq!((&dark, &white), (&ColorLut::flat(0), &ColorLut::flat(255)));
        assert_eq!(ColorLut::composite(&[(&dark, 1.0)]), dark);
        // What they leave is the colour itself.
        assert_eq!(at(&ColorLut::composite(&[(&dark, 0.5)]), 15, 0, 15), [128, 0, 128]);
        assert_eq!(at(&ColorLut::composite(&[(&dark, 0.75), (&white, 0.25)]), 4, 5, 6), [64; 3]);
    }
}
