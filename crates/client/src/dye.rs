//! Skin dyes: how WildStar colours hair, facial hair and other dyeable skin
//! layers. Reverse-engineered from `WildStar64.exe` (the component compositor and
//! its `Shaders/ComponentPS` pixel shader); see `docs/CHARACTERS.md`.
//!
//! A dyeable `ItemDisplay` carries a `skinDyeMap` next to its colour map, plus an
//! `itemColorSetId`. The colour set (`ItemColorSet.tbl`) names three
//! `DyeColorRamp` rows, one per dye channel; each ramp's `rampIndex` is a row of
//! the 256-wide `Art/Dev/DyeColor_Skin_Ramp.tex` gradient strip. The client packs
//! the three ramp indices into one 32-bit value,
//! `0x8000_0000 | ramp2 << 20 | ramp1 << 10 | ramp0`, the same layout as the
//! server `ItemVisual.dye_data` (which overrides the colour set when its high bit
//! is set).
//!
//! When the layer is composited into the skin atlas, each texel whose dye value
//! `d` (red channel) is non-zero has its colour blended toward the ramp:
//! `rgb = lerp(rgb, ramp[row = ramp0][u = d], weight)`. Skin uses only channel 0
//! (armour packs three channels into thirds of `d`; not needed here). The weight
//! depends on how the dye map is stored:
//! - **L8** (every character dye map): the shader can't read a second channel,
//!   so the weight is the dyed fraction of the texel's 3×3 neighbourhood. That is
//!   1 inside a dyed area and fades over its one-texel border (anti-aliasing).
//! - anything else: the dye map's green channel.
//!
//! Ramp index 0 means "undyed": the layer keeps its colour map unchanged.
//!
//! Armour layers (`armorDyeMap`, composited into the armour atlas) sample
//! `Art/Dev/DyeColor_Armor_Ramp.tex` instead and use all three channels: the
//! dye value is split into thirds, `s = 3d - 1.5/255`, whose whole part picks
//! the ramp and whose fraction is the position along it (`ComponentPS`, see
//! `docs/CHARACTERS.md` "Dyes").

use std::collections::HashMap;

use openstar_vfs::tbl::Tbl;
use openstar_vfs::tex::{self, Texture};
use openstar_vfs::FileSystem;

/// The gradient strip every skin dye samples (one ramp per row).
const SKIN_RAMP: &str = "ClientData://Art/Dev/DyeColor_Skin_Ramp.tex";

/// The gradient strip armour dyes sample.
const ARMOR_RAMP: &str = "ClientData://Art/Dev/DyeColor_Armor_Ramp.tex";

/// High bit of a packed dye value: "this carries dye ramps".
pub const HAS_DYE: u32 = 0x8000_0000;

/// The ramp strip plus the tables that turn a colour set into ramp rows.
pub struct SkinDyes {
    ramp: Texture,
    /// The armour ramp strip, `None` when it does not decode (armour stays undyed).
    armor_ramp: Option<Texture>,
    /// `DyeColorRamp` id → `rampIndex` (row in the ramp strip).
    ramp_index: HashMap<u32, u32>,
    /// `ItemColorSet` id → its three `DyeColorRamp` ids.
    colour_sets: HashMap<u32, [u32; 3]>,
}

impl SkinDyes {
    /// Load the skin ramp strip and the dye tables, or `None` (with a warning) if
    /// any is missing, in which case layers keep their undyed colour.
    pub fn load(fs: &FileSystem) -> Option<SkinDyes> {
        let ramp = match fs.read(SKIN_RAMP).map(|b| tex::decode(&b)) {
            Ok(Ok(t)) => t,
            _ => {
                log::warn!("dyes: {SKIN_RAMP} unavailable; skin layers stay undyed");
                return None;
            }
        };
        let ramps = read_tbl(fs, "ClientData://DB/DyeColorRamp.tbl")?;
        let sets = read_tbl(fs, "ClientData://DB/ItemColorSet.tbl")?;

        let (r_id, r_index) = (ramps.field_index("ID")?, ramps.field_index("rampIndex")?);
        let ramp_index = (0..ramps.record_count())
            .map(|r| (ramps.get_uint(r, r_id), ramps.get_uint(r, r_index)))
            .collect();

        let s_id = sets.field_index("ID")?;
        let s_ramps = [
            sets.field_index("dyeColorRampId00")?,
            sets.field_index("dyeColorRampId01")?,
            sets.field_index("dyeColorRampId02")?,
        ];
        let colour_sets = (0..sets.record_count())
            .map(|r| (sets.get_uint(r, s_id), s_ramps.map(|f| sets.get_uint(r, f))))
            .collect();

        let armor_ramp = match fs.read(ARMOR_RAMP).map(|b| tex::decode(&b)) {
            Ok(Ok(t)) => Some(t),
            _ => {
                log::warn!("dyes: {ARMOR_RAMP} unavailable; armour layers stay undyed");
                None
            }
        };
        Some(SkinDyes { ramp, armor_ramp, ramp_index, colour_sets })
    }

    /// Pack a colour set's three ramps into the client's dye value (0 when the
    /// set is 0 or unknown). A ramp id that doesn't resolve packs as row 0.
    pub fn pack_colour_set(&self, colour_set_id: u32) -> u32 {
        if colour_set_id == 0 {
            return 0;
        }
        let Some(ids) = self.colour_sets.get(&colour_set_id) else { return 0 };
        let row = |id: &u32| self.ramp_index.get(id).copied().unwrap_or(0) & 0x3FF;
        HAS_DYE | row(&ids[2]) << 20 | row(&ids[1]) << 10 | row(&ids[0])
    }

    /// Dye a colour crop in place from its matching dye crop (both RGBA8, `w × h`)
    /// using the packed dye value. `dye_l8` says the dye map is stored as L8 (see
    /// the module docs for why that changes the blend weight). A no-op when the
    /// value carries no dye or channel 0's ramp is row 0.
    pub fn apply(&self, color: &mut [u8], dye: &[u8], w: u32, h: u32, dye_l8: bool, packed: u32) {
        let row = packed & 0x3FF;
        if packed & HAS_DYE == 0 || row == 0 || row >= self.ramp.height {
            return;
        }
        let (w, h) = (w as usize, h as usize);
        let red = |x: usize, y: usize| dye[(y * w + x) * 4];
        for y in 0..h {
            for x in 0..w {
                let d = red(x, y);
                if d == 0 {
                    continue;
                }
                let weight = if dye_l8 {
                    // 1 + the dyed texels among the 8 neighbours, over 9 (the edge
                    // is clamped, as the shader's sampler clamps the region crop).
                    let mut n = 1u32;
                    for (dx, dy) in NEIGHBOURS {
                        let nx = (x as isize + dx).clamp(0, w as isize - 1) as usize;
                        let ny = (y as isize + dy).clamp(0, h as isize - 1) as usize;
                        n += (red(nx, ny) != 0) as u32;
                    }
                    n as f32 / 9.0
                } else {
                    dye[(y * w + x) * 4 + 1] as f32 / 255.0
                };
                let ramp = self.sample(row, d);
                let i = (y * w + x) * 4;
                for c in 0..3 {
                    let v = color[i + c] as f32;
                    color[i + c] = (v + (ramp[c] - v) * weight).round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }

    /// Dye an armour colour crop in place from its dye crop: like [`Self::apply`],
    /// but the dye value picks one of the three packed ramps (thirds of `d`) from
    /// the armour strip. A texel whose ramp is row 0 stays undyed.
    pub fn apply_armor(&self, color: &mut [u8], dye: &[u8], w: u32, h: u32, dye_l8: bool, packed: u32) {
        let Some(ramp) = &self.armor_ramp else { return };
        if packed & HAS_DYE == 0 {
            return;
        }
        let rows = [packed & 0x3FF, packed >> 10 & 0x3FF, packed >> 20 & 0x3FF];
        let (w, h) = (w as usize, h as usize);
        let red = |x: usize, y: usize| dye[(y * w + x) * 4];
        for y in 0..h {
            for x in 0..w {
                let d = red(x, y);
                if d == 0 {
                    continue;
                }
                let s = (3.0 * d as f32 - 1.5) / 255.0;
                let channel = (s.floor().max(0.0) as usize).min(2);
                let row = rows[channel];
                if row == 0 || row >= ramp.height {
                    continue;
                }
                let weight = if dye_l8 {
                    let mut n = 1u32;
                    for (dx, dy) in NEIGHBOURS {
                        let nx = (x as isize + dx).clamp(0, w as isize - 1) as usize;
                        let ny = (y as isize + dy).clamp(0, h as isize - 1) as usize;
                        n += (red(nx, ny) != 0) as u32;
                    }
                    n as f32 / 9.0
                } else {
                    dye[(y * w + x) * 4 + 1] as f32 / 255.0
                };
                let tone = sample_ramp(ramp, row, (s - channel as f32).clamp(0.0, 1.0));
                let i = (y * w + x) * 4;
                for c in 0..3 {
                    let v = color[i + c] as f32;
                    color[i + c] = (v + (tone[c] - v) * weight).round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }

    /// Sample ramp `row` at dye value `d`, linearly filtered along the row. The
    /// shader's `u = d - 0.5/255` spans texel centres (first texel at `u = 0`,
    /// last at `u = 1`), so `d = 255` lands just short of the last texel.
    fn sample(&self, row: u32, d: u8) -> [f32; 3] {
        sample_ramp(&self.ramp, row, (d as f32 - 0.5) / 255.0)
    }
}

/// Sample `ramp`'s row `row` at `u` in `[0, 1]` (texel centre to texel centre),
/// linearly filtered along the row.
fn sample_ramp(ramp: &Texture, row: u32, u: f32) -> [f32; 3] {
    let rw = ramp.width as usize;
    let t = (u * (rw - 1) as f32).clamp(0.0, (rw - 1) as f32);
    let x0 = t.floor() as usize;
    let x1 = (x0 + 1).min(rw - 1);
    let f = t - x0 as f32;
    let base = row as usize * rw * 4;
    let px = |x: usize| &ramp.rgba[base + x * 4..base + x * 4 + 3];
    let (a, b) = (px(x0), px(x1));
    std::array::from_fn(|c| a[c] as f32 + (b[c] as f32 - a[c] as f32) * f)
}

const NEIGHBOURS: [(isize, isize); 8] =
    [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];

fn read_tbl(fs: &FileSystem, path: &str) -> Option<Tbl> {
    match fs.read(path).map(|b| Tbl::parse(&b)) {
        Ok(Ok(t)) => Some(t),
        _ => {
            log::warn!("dyes: {path} unavailable; skin layers stay undyed");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 4-wide ramp strip with two rows: row 0 black, row 1 a 0→255 red ramp.
    fn dyes() -> SkinDyes {
        let mut rgba = vec![0u8; 4 * 2 * 4];
        for x in 0..4 {
            let i = (4 + x) * 4;
            rgba[i] = (x * 85) as u8;
            rgba[i + 3] = 255;
        }
        SkinDyes {
            ramp: Texture { width: 4, height: 2, rgba: rgba.clone() },
            armor_ramp: Some(Texture { width: 4, height: 2, rgba }),
            ramp_index: HashMap::from([(10, 1), (11, 0)]),
            colour_sets: HashMap::from([(7, [10, 11, 10])]),
        }
    }

    #[test]
    fn packs_colour_set_like_the_client() {
        let d = dyes();
        assert_eq!(d.pack_colour_set(7), HAS_DYE | 1 << 20 | 0 << 10 | 1);
        assert_eq!(d.pack_colour_set(0), 0);
        assert_eq!(d.pack_colour_set(99), 0);
    }

    #[test]
    fn l8_dye_replaces_inside_and_skips_zero_texels() {
        let d = dyes();
        // 3×3 crop, fully dyed at max value except the top-left texel.
        let mut dye = vec![255u8; 9 * 4];
        dye[0] = 0;
        let mut color = vec![50u8; 9 * 4];
        d.apply(&mut color, &dye, 3, 3, true, HAS_DYE | 1);
        assert_eq!(&color[0..3], &[50, 50, 50]); // undyed texel untouched
        // Bottom-right: all 9 neighbours (clamped) dyed → fully the ramp's top
        // end (≈ the last texel, 255 red; d = 255 sits just short of it).
        let br = &color[8 * 4..8 * 4 + 3];
        assert!(br[0] >= 254 && br[1] == 0 && br[2] == 0, "{br:?}");
        // Centre: 8 of 9 dyed → 8/9 of the way to the ramp (green/blue 50 → ~6).
        let c = &color[4 * 4..4 * 4 + 3];
        assert!((c[0] as i32 - 233).abs() <= 1 && c[1] == 6 && c[2] == 6, "{c:?}");
    }

    #[test]
    fn armor_dye_picks_the_channel_by_third() {
        let d = dyes();
        // Channel 0 (low third) has ramp row 1; channel 1 has row 0 (undyed).
        let packed = HAS_DYE | 0 << 10 | 1;
        let mut low = [100u8, 100, 100, 255];
        d.apply_armor(&mut low, &[60, 255, 0, 255], 1, 1, false, packed);
        assert_ne!(low, [100, 100, 100, 255]);
        let mut mid = [100u8, 100, 100, 255];
        d.apply_armor(&mut mid, &[128, 255, 0, 255], 1, 1, false, packed);
        assert_eq!(mid, [100, 100, 100, 255]);
    }

    #[test]
    fn non_l8_weight_is_green_and_row_zero_is_undyed() {
        let d = dyes();
        let dye = [255u8, 0, 0, 255];
        let mut color = [100u8, 100, 100, 255];
        d.apply(&mut color, &dye, 1, 1, false, HAS_DYE | 1);
        assert_eq!(color, [100, 100, 100, 255]); // green 0 → weight 0
        d.apply(&mut color, &[255, 255, 0, 255], 1, 1, true, HAS_DYE); // ramp row 0
        assert_eq!(color, [100, 100, 100, 255]);
        d.apply(&mut color, &[255, 255, 0, 255], 1, 1, false, 1); // no HAS_DYE bit
        assert_eq!(color, [100, 100, 100, 255]);
    }
}
