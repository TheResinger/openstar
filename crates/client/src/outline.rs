//! The outline around the marked unit (`spec/rules/unit-highlight.md` §1 to §3): which models are outlined, and in
//! which colour. `scene/outline.rs` draws it.
//!
//! The colour comes from `UI\Interface\Selection.m3`, which the client keeps playing for it alone
//! (`FUN_1402f7980`, §3.2): a sequence per disposition, started when the marked unit changes (`FUN_1403e5c80`, §2),
//! and the render state that the model's bone 60 takes is the colour.

use std::sync::Arc;

use glam::Vec4;
use openstar_vfs::m3::{Animation, Bone, Model, RenderState};
use openstar_vfs::FileSystem;

use crate::particles::{render_states, At, StateValue};

const SELECTION_MODEL: &str = "UI\\Interface\\Selection.m3";
/// The id of the bone whose render state is the colour (`FUN_1402f7980`'s argument, 0x3c).
const COLOUR_BONE: u16 = 60;
/// What the model plays before any unit is marked (0x4C5).
const SEQ_IDLE: u16 = 1221;

/// The sequence for a disposition: 0 hostile (0x4C9), 1 neutral (0x4CB), 2 friendly (0x4CA).
fn disposition_sequence(disposition: u32) -> u16 {
    match disposition {
        0 => 1225,
        1 => 1227,
        _ => 1226,
    }
}

/// The unit to outline this frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Marked {
    pub unit: u32,
    /// Its disposition to the player; `None` for a unit whose marking starts no sequence
    /// (`Units::marked_disposition`).
    pub disposition: Option<u32>,
    /// The units whose models are outlined for it (`Units::marked_models`).
    pub models: Vec<u32>,
}

/// The outline to draw this frame.
#[derive(Debug, Clone, PartialEq)]
pub struct OutlineDraw {
    pub models: Vec<u32>,
    /// R, G, B, A. `edgePS` leaves the alpha out: the line's comes from how much of an edge a pixel is.
    pub colour: Vec4,
}

/// What of the selection model gives the colour.
struct Selection {
    states: Vec<RenderState>,
    /// The state bone [`COLOUR_BONE`] takes.
    state: usize,
    animations: Vec<Animation>,
}

/// The selection model and the sequence it plays.
pub struct Outline {
    /// `None` without the model or its bone: the colour is then white, as the client's is without the bone.
    model: Option<Selection>,
    marked: u32,
    sequence: u16,
    /// How long it has played, ms.
    elapsed_ms: f32,
}

impl Outline {
    pub fn load(fs: &Arc<FileSystem>) -> Outline {
        let path = crate::scene::qualify_path(SELECTION_MODEL);
        let model = fs.read(&path).map_err(anyhow::Error::from).and_then(|b| Ok(Model::parse(&b)?));
        match model {
            Ok(m) => Outline::new(Selection::new(&m.bones, m.render_states, m.animations)),
            Err(e) => {
                log::warn!("outline: {path}: {e:#}");
                Outline::new(None)
            }
        }
    }

    fn new(model: Option<Selection>) -> Outline {
        Outline { model, marked: 0, sequence: SEQ_IDLE, elapsed_ms: 0.0 }
    }

    /// Move on by `dt` seconds with `marked` marked. A newly marked unit starts its disposition's sequence, which then
    /// runs on whatever becomes of the disposition; one with none leaves the model playing what it plays.
    /// The colour changes at once, those sequences having no blend time.
    pub fn tick(&mut self, dt: f32, marked: Option<Marked>) -> Option<OutlineDraw> {
        self.elapsed_ms += dt.max(0.0) * 1000.0;
        let unit = marked.as_ref().map_or(0, |m| m.unit);
        if unit != self.marked {
            self.marked = unit;
            if let Some(disposition) = marked.as_ref().and_then(|m| m.disposition) {
                self.sequence = disposition_sequence(disposition);
                self.elapsed_ms = 0.0;
            }
        }
        marked.map(|m| OutlineDraw { models: m.models, colour: self.colour() })
    }

    /// The colour the model gives now (`FUN_1402f7980`), white without the bone or its state.
    fn colour(&self) -> Vec4 {
        self.model.as_ref().and_then(|m| m.colour(self.sequence, self.elapsed_ms)).unwrap_or(Vec4::ONE)
    }
}

impl Selection {
    fn new(bones: &[Bone], states: Vec<RenderState>, animations: Vec<Animation>) -> Option<Selection> {
        let state = bones.iter().find(|b| b.id == COLOUR_BONE)?.render_state.into();
        Some(Selection { states, state, animations })
    }

    /// The state's colour `elapsed_ms` into `sequence`, with its opacity (`+0x20`) as alpha.
    fn colour(&self, sequence: u16, elapsed_ms: f32) -> Option<Vec4> {
        let time = self.animations.iter().find(|a| a.sequence_id == sequence).map_or(0, |a| {
            let length = a.end_ms.saturating_sub(a.start_ms);
            let into = elapsed_ms.round() as u32;
            a.start_ms + if a.loops() { into % length.max(1) } else { into.min(length) }
        });
        let states = render_states(&self.states, At { main: time, layers: &[] }, None, StateValue::DEFAULT);
        states.get(self.state).map(|s| s.colour.truncate().extend(s.opacity))
    }
}

/// `OPENSTAR_WORLD_OUTLINE=<hostile|neutral|friendly>`: outline the player's own figure as a unit of that disposition,
/// to capture the outline in an offline world, which has no other units.
pub fn debug_disposition() -> Option<u32> {
    let value = std::env::var("OPENSTAR_WORLD_OUTLINE").ok()?;
    let found = ["hostile", "neutral", "friendly"].iter().position(|d| value.eq_ignore_ascii_case(d));
    if found.is_none() {
        log::warn!("OPENSTAR_WORLD_OUTLINE {value}: not hostile, neutral or friendly");
    }
    found.map(|d| d as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marked(unit: u32, disposition: Option<u32>) -> Option<Marked> {
        Some(Marked { unit, disposition, models: vec![unit] })
    }

    /// What [`Outline::tick`] gives, as bytes.
    fn rgba(outline: &mut Outline, ms: f32, unit: u32, disposition: Option<u32>) -> [u8; 4] {
        let draw = outline.tick(ms / 1000.0, marked(unit, disposition)).unwrap();
        assert_eq!(draw.models, [unit]);
        (draw.colour * 255.0).round().to_array().map(|v| v as u8)
    }

    /// A model like the client's: bone 60 names state 1, whose colour (stored B, G, R) and opacity run per sequence.
    fn selection() -> Option<Selection> {
        let bone = |id, render_state| Bone {
            id,
            render_state,
            parent: None,
            name_hash: 0,
            flags: 0,
            scale: Vec::new(),
            scale_divisor: Vec::new(),
            translation: Vec::new(),
            rotation: Vec::new(),
            bind: glam::Mat4::IDENTITY.to_cols_array(),
            inverse_bind: glam::Mat4::IDENTITY.to_cols_array(),
            bind_position: [0.0; 3],
        };
        let seq = |sequence_id, start_ms| Animation {
            sequence_id, flags: 0, region: 0, weight: 100, blend_ms: 0, start_ms, end_ms: start_ms + 1000,
            ..Default::default()
        };
        let state = RenderState {
            parent: 2,
            colour: vec![(0, [1, 2, 3, 255]), (1000, [1, 2, 3, 255]), (2000, [0, 0, 200, 255]), (3000, [0, 0, 200, 255]),
                (4000, [0, 100, 0, 255]), (5000, [0, 100, 0, 255])],
            scalar_38: vec![(0, 255), (2000, 100), (2100, 200), (3000, 250), (4000, 50), (5000, 50)],
            ..Default::default()
        };
        let states = vec![RenderState { parent: 2, ..Default::default() }, state];
        // The bone is found by its id, not its place.
        assert!(Selection::new(&[bone(7, 1)], states.clone(), Vec::new()).is_none());
        let sequences = vec![seq(SEQ_IDLE, 0), seq(1225, 2000), seq(1226, 4000)];
        Selection::new(&[bone(7, 0), bone(COLOUR_BONE, 1)], states, sequences)
    }

    #[test]
    fn the_colour_and_alpha_follow_the_sequence() {
        let mut o = Outline::new(selection());
        assert_eq!(rgba(&mut o, 500.0, 5, Some(0)), [200, 0, 0, 100]);
        assert_eq!(rgba(&mut o, 50.0, 5, Some(0)), [200, 0, 0, 150]);
        assert_eq!(rgba(&mut o, 50.0, 5, Some(0)), [200, 0, 0, 200]);
        // It does not loop: the end holds.
        assert_eq!(rgba(&mut o, 9000.0, 5, Some(0)), [200, 0, 0, 250]);
        assert_eq!(rgba(&mut o, 9000.0, 5, Some(0)), [200, 0, 0, 250]);
    }

    #[test]
    fn a_newly_marked_unit_starts_its_sequence() {
        let mut o = Outline::new(selection());
        assert_eq!(rgba(&mut o, 0.0, 5, Some(0)), [200, 0, 0, 100]);
        // The disposition is read only when the marked unit changes.
        assert_eq!(rgba(&mut o, 100.0, 5, Some(2)), [200, 0, 0, 200]);
        assert_eq!(rgba(&mut o, 100.0, 6, Some(2)), [0, 100, 0, 50]);
        // Unmarked and marked again it starts over.
        assert_eq!(rgba(&mut o, 0.0, 5, Some(0)), [200, 0, 0, 100]);
        assert_eq!(o.tick(0.1, None), None);
        assert_eq!(rgba(&mut o, 0.0, 5, Some(0)), [200, 0, 0, 100]);
        // One that starts none keeps what plays, here from 100 to 200 ms into it.
        assert_eq!(rgba(&mut o, 100.0, 9, None), [200, 0, 0, 200]);
    }

    #[test]
    fn white_without_the_bone() {
        assert_eq!(rgba(&mut Outline::new(None), 0.0, 5, Some(0)), [255; 4]);
    }

    /// The colours of the client's own model, `spec/rules/unit-highlight.md` §3.2's table:
    /// `OPENSTAR_DATA_PATH=<Patch> cargo test -p openstar-client -- --ignored selection_model`
    #[test]
    #[ignore]
    fn selection_model_colours() {
        let fs = FileSystem::mount(std::env::var("OPENSTAR_DATA_PATH").expect("OPENSTAR_DATA_PATH")).unwrap();
        let mut o = Outline::load(&Arc::new(fs));
        for a in &o.model.as_ref().unwrap().animations {
            if (1225..=1227).contains(&a.sequence_id) {
                assert_eq!((a.loops(), a.end_ms - a.start_ms, a.blend_ms), (false, 2000, 0));
            }
        }
        // The alpha at 0, 33, 100, 200 and 333 ms, at its lowest, and from the end on.
        let expected = [
            (0, [255, 55, 32], 233, (1467, 64)),
            (1, [255, 204, 0], 233, (1467, 64)),
            (2, [102, 255, 76], 232, (967, 128)),
        ];
        for (disposition, [r, g, b], at_200, lowest) in expected {
            let mut at = 0;
            for (ms, alpha) in [(0, 191), (33, 193), (100, 205), (200, at_200), (333, 255), lowest, (2000, 255), (9000, 255)] {
                let got = rgba(&mut o, (ms - at) as f32, disposition + 1, Some(disposition));
                assert_eq!(got, [r, g, b, alpha], "{disposition} at {ms} ms");
                at = ms;
            }
        }
    }
}
