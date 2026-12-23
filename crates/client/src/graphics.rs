//! The graphics quality settings the Options screen's Video page sets, read from the console variables and applied
//! to what the renderer and the world streaming already have: the view distance, the gamma, the texture filter and
//! the scene's render target scale.
//!
//! - `lod.viewDistance` (256..1024, default 640): the client packs the variable's value into its LOD settings
//!   (`FUN_14043ddb0`, into the renderer's `+0x72f0`, lowered only while virtual memory runs short), and keeps the
//!   terrain within it loaded. We stream whole tiles out to it ([`crate::world::Streamer`]) and draw the world out
//!   to it, where the fog closes it off (`scene::fog`).
//! - `lod.farFogDistance` (1024..2048, default 1536): how far the shape of the land is drawn past that, in the fog's
//!   colour alone, from the map's `_Low` tiles (`spec/rules/fog.md` §5).
//! - `lod.fogMapSize` (32..128, default 64) is the side of the small target the client draws the fog's colours toward
//!   each direction into. We work them out at each pixel, so it has nothing to change.
//! - `ppp.gamma` (0.01..2, default 1): the gamma `WorldPS` raises the graded frame to. `FUN_140258cc0` copies the
//!   variable's value (`DAT_140c40120`) into the first constant of the grade ([`crate::post`]).
//! - `lod.textureFilter` (0..2, default 2): the Options page's Texture Filtering list sets 0 for Bilinear, 1 for
//!   Trilinear and 2 for Anisotropic (`OnTextureFilteringRadio`, labels `CRB_Bilinear` / `CRB_Trilinear` /
//!   `CRB_Anisotropic`). The client passes it in the same LOD settings (`FUN_14043ddb0`, slot 7). **PROVISIONAL**:
//!   where the renderer turns it into a sampler is not traced; we take bilinear as linear filtering with the
//!   nearest mip level, trilinear as linear between mip levels, and anisotropic as trilinear with the device's
//!   largest anisotropy, at most 16.
//! - `lod.texLodBias` (-10..10, default 0): **PROVISIONAL**: taken as the samplers' mip level bias.
//! - `lod.renderTargetScale` (0.25..1, default 1): the Options page's Render Scale list sets 1, 0.75 or 0.5.
//!   **PROVISIONAL**: taken as the scale of the 3D scene's target against the window, which the post chain then
//!   stretches over the frame; the UI is drawn at full size.
//! - `draw.shadows` (default on) and `lod.shadowMapSize` (1024..4096, default 2048): the land renderer's flag 0x20000
//!   and the shadow map's side in texels (`FUN_14043ddb0`, slots 0 and 12). The map covers an area in proportion to
//!   its side, so the size is how far the shadows go rather than how sharp they are ([`crate::shadow`]). The client
//!   lowers the size only while virtual memory runs short.
//! - `lod.clutterDistance` (32..128, default 64) and `lod.clutterDensity` (0..2, default 1): how far the ground's clutter
//!   is drawn, in metres, and whether a quarter, half or all of it stands ([`crate::clutter`]; `spec/rules/clutter.md`
//!   §7). `FUN_14043ddb0` packs them into slots 5 and 6. The client holds them to 64 and 1 only while virtual memory
//!   runs short.
//!
//! `ppp.cc` turns on `WorldPS` #1, the grade with the sky's 3D colour LUT (`FUN_140258cc0` picks the shader by
//! `DAT_140c400e0`, the variable's value); we do not apply the LUT, so it changes nothing yet.

use openstar_lua::{CVar, ConsoleVariables};

use crate::clutter::ClutterSettings;
use crate::shadow::ShadowSettings;

pub const VIEW_DISTANCE: &str = "lod.viewDistance";
pub const FAR_FOG_DISTANCE: &str = "lod.farFogDistance";
pub const GAMMA: &str = "ppp.gamma";
pub const TEXTURE_FILTER: &str = "lod.textureFilter";
pub const TEX_LOD_BIAS: &str = "lod.texLodBias";
pub const RENDER_TARGET_SCALE: &str = "lod.renderTargetScale";
pub const SHADOWS: &str = "draw.shadows";
pub const SHADOW_MAP_SIZE: &str = "lod.shadowMapSize";
pub const CLUTTER_DENSITY: &str = "lod.clutterDensity";
pub const CLUTTER_DISTANCE: &str = "lod.clutterDistance";

/// `lod.textureFilter`'s three values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureFilter {
    Bilinear,
    Trilinear,
    Anisotropic,
}

/// The sampler the scene's textures are read through.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SamplerSettings {
    pub filter: TextureFilter,
    pub lod_bias: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GraphicsSettings {
    pub view_distance: f32,
    pub far_fog_distance: f32,
    pub gamma: f32,
    pub sampler: SamplerSettings,
    pub render_scale: f32,
    pub shadows: ShadowSettings,
    pub clutter: ClutterSettings,
}

impl Default for GraphicsSettings {
    /// The client's defaults.
    fn default() -> Self {
        GraphicsSettings {
            view_distance: crate::world::LOAD_RADIUS,
            far_fog_distance: crate::world::FAR_RADIUS,
            gamma: 1.0,
            sampler: SamplerSettings { filter: TextureFilter::Anisotropic, lod_bias: 0.0 },
            render_scale: 1.0,
            shadows: ShadowSettings::default(),
            clutter: ClutterSettings::default(),
        }
    }
}

impl GraphicsSettings {
    /// The variables a change of which is read again.
    pub fn affected_by(name: &str) -> bool {
        [
            VIEW_DISTANCE, FAR_FOG_DISTANCE, GAMMA, TEXTURE_FILTER, TEX_LOD_BIAS, RENDER_TARGET_SCALE, SHADOWS,
            SHADOW_MAP_SIZE, CLUTTER_DENSITY, CLUTTER_DISTANCE,
        ]
            .iter()
            .any(|n| n.eq_ignore_ascii_case(name))
    }

    pub fn read(cvars: &ConsoleVariables) -> GraphicsSettings {
        let cvars = cvars.borrow();
        let d = GraphicsSettings::default();
        // The store keeps every number within its variable's range.
        let num = |name: &str, default: f32| match cvars.value(name) {
            Some(CVar::Number(n)) => *n as f32,
            _ => default,
        };
        let filter = match cvars.value(TEXTURE_FILTER) {
            Some(CVar::Number(n)) if *n < 0.5 => TextureFilter::Bilinear,
            Some(CVar::Number(n)) if *n < 1.5 => TextureFilter::Trilinear,
            _ => TextureFilter::Anisotropic,
        };
        GraphicsSettings {
            view_distance: num(VIEW_DISTANCE, d.view_distance),
            far_fog_distance: num(FAR_FOG_DISTANCE, d.far_fog_distance),
            gamma: num(GAMMA, d.gamma),
            sampler: SamplerSettings { filter, lod_bias: num(TEX_LOD_BIAS, d.sampler.lod_bias) },
            render_scale: num(RENDER_TARGET_SCALE, d.render_scale),
            shadows: ShadowSettings {
                on: match cvars.value(SHADOWS) {
                    Some(CVar::Bool(on)) => *on,
                    _ => d.shadows.on,
                },
                map_size: num(SHADOW_MAP_SIZE, d.shadows.map_size as f32) as u32,
            },
            clutter: ClutterSettings {
                density: num(CLUTTER_DENSITY, d.clutter.density as f32) as u32,
                distance: num(CLUTTER_DISTANCE, d.clutter.distance),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_read_the_options_values() {
        let cvars = openstar_lua::new_console_variables();
        assert_eq!(GraphicsSettings::read(&cvars), GraphicsSettings::default());
        {
            let mut c = cvars.borrow_mut();
            c.set(VIEW_DISTANCE, CVar::Number(920.0));
            c.set(FAR_FOG_DISTANCE, CVar::Number(2000.0));
            c.set(GAMMA, CVar::Number(1.4));
            c.set(TEXTURE_FILTER, CVar::Number(1.0));
            c.set(RENDER_TARGET_SCALE, CVar::Number(0.5));
            c.set(SHADOWS, CVar::Bool(false));
            c.set(SHADOW_MAP_SIZE, CVar::Number(4096.0));
            c.set(CLUTTER_DENSITY, CVar::Number(2.0));
            c.set(CLUTTER_DISTANCE, CVar::Number(96.0));
        }
        let g = GraphicsSettings::read(&cvars);
        assert_eq!((g.view_distance, g.far_fog_distance), (920.0, 2000.0));
        assert!((g.gamma - 1.4).abs() < 1e-6);
        assert_eq!(g.sampler.filter, TextureFilter::Trilinear);
        assert_eq!(g.render_scale, 0.5);
        assert_eq!(g.shadows, ShadowSettings { on: false, map_size: 4096 });
        assert_eq!(g.clutter, ClutterSettings { density: 2, distance: 96.0 });
        cvars.borrow_mut().set(TEXTURE_FILTER, CVar::Number(0.0));
        assert_eq!(GraphicsSettings::read(&cvars).sampler.filter, TextureFilter::Bilinear);
        assert!(GraphicsSettings::affected_by("LOD.viewDistance"));
        assert!(!GraphicsSettings::affected_by("camera.fovY"));
    }
}
