//! The models that show the player what to do in the world: the marks over the units' heads, the callouts of the units
//! something can be done with, and the hint arrow. What each unit has is the game state's ([`Units::overhead_icon`],
//! [`Units::callout`], [`Units::hint_arrow_views`]); here they are loaded, played and placed, and handed to the scene
//! with the spells' effect models.
//!
//! **Over the head** (`FUN_140478fd0`): the icon's model, playing its stand (150), is attached to the unit's model at
//! `ModelAttachment` 1 `NAME`, with the unit's size. A model without that point shows none. The icon turns to the camera
//! by its own billboard bones.
//!
//! **The callout** (`CCalloutManager`, `world + 0x73f8`, `FUN_140609d70`): a model drawn on the screen, not in the world. Its
//! unit is one of the screen's half width; it has the unit's point 0xa9, else 0x2e, else the middle of its model at its
//! origin, and is drawn in full size up to 30 m from the camera and gets smaller to half its size at 100 m (the console
//! variables' defaults at `0x140c45640`, `0x140c456a0` and `0x140c45700`). It shows up to a distance from the player
//! ([`Units::callout`]) and not while a cinematic plays. A callout for the settler's structures is a metre higher.
//! Here it is put a metre before the camera, at the size that gives the same picture, and drawn over all else.
//! **PROVISIONAL**: it plays the model's birth, stand and death; the client starts it with sequence 1225 and ends it
//! with 1231, which these models lack, and the events between them (`FUN_140607a00`) were not followed. The test of
//! whether the unit is in sight (its model's vtable `+0x108`) is not made, and the middle is the unit's place a metre up.
//!
//! **The hint arrow** ([`openstar_lua::hint_arrow`]).
//!
//! **The ring** under the player's target (`world + 0x6630`, `FUN_14055bac0`, `spec/rules/unit-highlight.md` §5): one of nine
//! models by the target's disposition and size ([`Ring`]), playing its stand at the target's `ModelAttachment` 9. A model
//! without that point has none. What the target's effects do to its colours they do to the ring too.

use std::collections::HashMap;
use std::sync::Arc;

use glam::{Mat4, Quat, Vec3};
use openstar_lua::activation::Callout;
use openstar_lua::hint_arrow::ARROW_HEIGHT;
use openstar_lua::world_state::NavArrow;
use openstar_lua::Units;
use openstar_vfs::FileSystem;

use crate::backdrop::CameraPose;
use crate::particles::{FxModel, FxSims, StateValue};
use crate::scene::{EffectMeshDraw, FxDraw, View};
use crate::spell_fx::{facing, FxLoader, Life, Slot, SEQ_STAND};

/// Where the draws' ids start, apart from the spells' (`spell_missile::ID_BASE`).
const ID_BASE: u64 = 3 << 61;

/// `ModelAttachment` 1, `NAME`.
const POINT_NAME: u16 = 1;
/// The points a callout goes to, the first the unit's model has (`0x140609f81`, `0x140609fba`).
const CALLOUT_POINTS: [u16; 2] = [0xa9, 0x2e];
/// A callout's size over the distance from the camera.
const FULL_SIZE_UP_TO: f32 = 30.0;
const SMALLEST_FROM: f32 = 100.0;
const SMALLEST: f32 = 0.5;
/// How far before the camera a callout is put.
const CALLOUT_DEPTH: f32 = 1.0;

/// `ModelAttachment` 9, where the ring lies.
const POINT_RING: u16 = 9;
/// The rings' models, small to large, each hostile, neutral and friendly (`0x140af6d40`).
const RINGS: [[&str; 3]; 3] = [
    [
        "Art\\FX\\UI\\Selection\\Selection_Hostile_Sml.m3",
        "Art\\FX\\UI\\Selection\\Selection_Neutral_Sml.m3",
        "Art\\FX\\UI\\Selection\\Selection_Friendly_Sml.m3",
    ],
    [
        "Art\\FX\\UI\\Selection\\Selection_Hostile_Med.m3",
        "Art\\FX\\UI\\Selection\\Selection_Neutral_Med.m3",
        "Art\\FX\\UI\\Selection\\Selection_Friendly_Med.m3",
    ],
    [
        "Art\\FX\\UI\\Selection\\Selection_Hostile_Lrg.m3",
        "Art\\FX\\UI\\Selection\\Selection_Neutral_Lrg.m3",
        "Art\\FX\\UI\\Selection\\Selection_Friendly_Lrg.m3",
    ],
];
/// The radii in the headers (`+0x3C0`) of the hostile ones, which `FUN_1403e5c80` keeps at `0x140c65880` for all.
const RING_RADII: [f32; 3] = [1.204, 1.983, 4.249];

/// The ring of a target.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Ring {
    model: &'static str,
    /// Its size at the target's attachment point.
    scale: f32,
}

impl Ring {
    /// The ring of a unit of `disposition` to the player (0 hostile, 1 neutral, 2 friendly), its hit radius `radius` and its
    /// size `size` (unit `+0x12c4`): the point has the unit's size, which is taken out again.
    fn of(disposition: u32, radius: f32, size: f32) -> Ring {
        let class = if radius <= RING_RADII[0] { 0 } else { 1 + usize::from(radius >= RING_RADII[2]) };
        let size = if size > 0.0 { size } else { 1.0 };
        Ring { model: RINGS[class][disposition.min(2) as usize], scale: radius / RING_RADII[class] / size }
    }
}

/// The units as the marks see them.
pub trait MarkStage {
    /// `unit`'s hit radius and its size.
    fn extent(&self, unit: u32) -> (f32, f32);
    /// What the effects on `unit` do to the colours of its model and of what hangs on it.
    fn overlay(&self, unit: u32) -> StateValue;
    /// Attachment point `id` of `unit`'s model in the world, `None` for a unit not drawn or a model without it.
    fn point(&self, unit: u32, id: u16) -> Option<Mat4>;
    /// Where `unit` stands, `None` for one not drawn.
    fn place(&self, unit: u32) -> Option<Vec3>;
}

/// A model that plays.
struct Run {
    id: u64,
    path: Arc<str>,
    /// Whether it plays its birth and its death about its stand.
    born: bool,
    /// Whether its stand is all there is of it.
    once: bool,
    playing: Option<(Arc<FxModel>, FxSims, Life)>,
    world: Mat4,
    skin: Vec<Mat4>,
    /// What its render states build on.
    root: StateValue,
}

impl Run {
    fn new(id: u64, path: Arc<str>) -> Run {
        Run { id, path, born: false, once: false, playing: None, world: Mat4::IDENTITY, skin: Vec::new(), root: StateValue::DEFAULT }
    }

    /// Advance by `dt_ms` at `world`. `false`: it is over, or its model does not load.
    fn advance(&mut self, dt_ms: f32, world: Mat4, view: View, loader: &mut FxLoader) -> bool {
        loader.request(&self.path);
        if self.playing.is_none() {
            let fx = match loader.get(&self.path) {
                Some(Slot::Ready(fx)) => fx.clone(),
                Some(Slot::Failed) => return false,
                _ => return true,
            };
            let life = match (self.born, self.once) {
                (true, _) => Life::held(&*fx),
                (_, true) => Life::once(SEQ_STAND, &*fx),
                _ => Life::looped(&*fx),
            };
            let sims = fx.sims(self.id);
            self.playing = Some((fx, sims, life.seeded(self.id)));
        }
        let Some((fx, sims, life)) = &mut self.playing else { return true };
        if life.advance(dt_ms, &**fx).is_none() {
            return false;
        }
        self.world = world;
        self.skin = fx.advance(sims, dt_ms, &life.sampled(fx), world, None, None, Some(view));
        true
    }

    /// End it: with its death, when it has one. `false`: it is gone.
    fn end(&mut self) -> bool {
        let Some((fx, _, life)) = &mut self.playing else { return false };
        if self.once {
            let dies = fx.window(crate::spell_fx::SEQ_DEATH).is_some();
            *life = Life::once(crate::spell_fx::SEQ_DEATH, &**fx);
            return dies;
        }
        life.dying() || life.end(&**fx)
    }

    fn draw(&self, particles: &mut Vec<FxDraw>, meshes: &mut Vec<EffectMeshDraw>) {
        let Some((fx, sims, life)) = &self.playing else { return };
        let layers = life.sampled(fx);
        particles.extend(fx.draws(sims, &layers, NO_TINT));
        if fx.has_mesh() && !self.skin.is_empty() {
            meshes.push(EffectMeshDraw { outline: None,
                id: self.id,
                path: self.path.clone(),
                fx: fx.clone(),
                world: self.world,
                skin: self.skin.clone(),
                states: fx.submesh_states(&layers, NO_TINT, self.root),
                skins: fx.skin_values(&layers),
                lights: fx.lights(&layers, self.root, self.world, &self.skin),
            });
        }
    }
}

/// What an effect without a `particleDiffuseColor` has.
const NO_TINT: [f32; 4] = [0.0; 4];

/// A callout that shows or goes.
struct CalloutRun {
    kind: Callout,
    run: Run,
    going: bool,
}

/// The marks playing.
pub struct UnitMarks {
    loader: FxLoader,
    heads: HashMap<u32, Run>,
    callouts: HashMap<u32, CalloutRun>,
    /// By the arrow's key.
    arrows: HashMap<u64, Run>,
    /// The target's ring, with the target and its size when it was put there: neither is looked at again while the model
    /// stays the same (`0x14055bc4f`).
    ring: Option<(u32, Ring, Run)>,
    /// The arrows that play their death.
    dying: Vec<Run>,
    plays: u64,
    paths: HashMap<String, Arc<str>>,
}

/// How far round the view's cone a unit's icon is still kept up to date, and how high over its feet the icon is
/// taken to be for that (m): generous, as the cone is tested and not the icon's own size.
const SIGHT_MARGIN: f32 = 8.0;
const SIGHT_HEIGHT: f32 = 2.0;

impl UnitMarks {
    pub fn new(fs: Arc<FileSystem>) -> UnitMarks {
        UnitMarks {
            loader: FxLoader::new(fs, "unit-marks"),
            heads: HashMap::new(),
            callouts: HashMap::new(),
            arrows: HashMap::new(),
            ring: None,
            dying: Vec::new(),
            plays: 0,
            paths: HashMap::new(),
        }
    }

    /// Forgets the marks, as a world is left.
    pub fn clear(&mut self) {
        self.heads.clear();
        self.callouts.clear();
        self.arrows.clear();
        self.ring = None;
        self.dying.clear();
    }

    /// `flags`: bits of the draw's id beside the number.
    fn start(&mut self, path: &str, flags: u64) -> Run {
        self.plays += 1;
        let path = self.paths.entry(path.to_string()).or_insert_with(|| crate::scene::qualify_path(path).into());
        Run::new(ID_BASE | flags | self.plays, path.clone())
    }

    /// Advance by `dt` seconds: the marks of the units in `others`, seen by `camera` in a picture of `aspect`, and the
    /// arrow of the player standing at `player` and facing `yaw`. `quiet`: a cinematic plays, and nothing marks the units.
    #[allow(clippy::too_many_arguments)]
    pub fn tick(
        &mut self,
        dt: f32,
        units: &Units,
        others: &[(u32, Vec3)],
        stage: &impl MarkStage,
        (player, yaw): (Vec3, f32),
        (camera, aspect): (CameraPose, f32),
        quiet: bool,
    ) -> (Vec<FxDraw>, Vec<EffectMeshDraw>) {
        self.loader.poll();
        let dt_ms = (dt * 1000.0).max(0.0);
        let view = View { eye: camera.eye, up: camera.up };
        let (mut heads, mut callouts) = (std::mem::take(&mut self.heads), std::mem::take(&mut self.callouts));
        let part = crate::frame_profile::span("      marks: heads");
        // A unit the camera does not look toward keeps the icon it has and is not asked for one: every unit the
        // server told of was asked each frame, and its icon's model run, most of them out of sight.
        let reach = (camera.fov_y * 0.5).tan() * (1.0 + aspect * aspect).sqrt();
        let in_sight = |at: Vec3| {
            let to = at + Vec3::Y * SIGHT_HEIGHT - camera.eye;
            let ahead = to.dot(camera.forward);
            ahead > -SIGHT_MARGIN && (to - camera.forward * ahead).length() <= ahead.max(0.0) * reach + SIGHT_MARGIN
        };
        for &(unit, at) in others.iter().filter(|_| !quiet) {
            if !in_sight(at) {
                if let Some(run) = heads.remove(&unit) {
                    self.heads.insert(unit, run);
                }
                continue;
            }
            let Some(icon) = units.overhead_icon(unit) else { continue };
            let Some(at) = stage.point(unit, POINT_NAME) else { continue };
            let path = crate::scene::qualify_path(&icon);
            let mut run = heads.remove(&unit).filter(|r| *r.path == *path).unwrap_or_else(|| self.start(&icon, 0));
            if run.advance(dt_ms, at, view, &mut self.loader) {
                self.heads.insert(unit, run);
            }
        }
        drop(part);
        let part = crate::frame_profile::span("      marks: callouts");
        for &(unit, at) in others {
            let wanted = units.callout(unit).filter(|&(_, range)| !quiet && at.distance(player) < range).map(|(k, _)| k);
            let old = callouts.remove(&unit);
            let mut run = match (old, wanted) {
                (Some(c), Some(kind)) if c.kind == kind && !c.going => c,
                (_, Some(kind)) => {
                    let run = Run { born: true, ..self.start(kind.model(), EffectMeshDraw::ON_SCREEN) };
                    CalloutRun { kind, run, going: false }
                }
                (Some(mut c), None) => {
                    c.going = true;
                    if !c.run.end() {
                        continue;
                    }
                    c
                }
                (None, None) => continue,
            };
            let point = CALLOUT_POINTS.iter().find_map(|&id| stage.point(unit, id)).map(|m| m.w_axis.truncate());
            let Some(mut to) = point.or_else(|| Some(stage.place(unit)? + Vec3::Y)) else { continue };
            if run.kind == Callout::SettlerMinfrastructure && point.is_none() {
                to += Vec3::Y;
            }
            // Behind the camera it is not drawn, but it is still there.
            let world = callout_world(to, &camera, aspect).unwrap_or(Mat4::from_scale(Vec3::ZERO));
            if run.run.advance(dt_ms, world, view, &mut self.loader) {
                self.callouts.insert(unit, run);
            }
        }
        drop(part);
        let part = crate::frame_profile::span("      marks: ring, arrows");
        self.tick_ring(dt_ms, units, stage, view);
        self.tick_arrows(dt_ms, units, (player, yaw), view);
        drop(part);
        let _part = crate::frame_profile::span("      marks: draws");
        let (mut particles, mut meshes) = (Vec::new(), Vec::new());
        let callouts = self.callouts.values().map(|c| &c.run).filter(|r| r.world.x_axis.length_squared() > 0.0);
        let ring = self.ring.as_ref().map(|r| &r.2);
        for run in self.heads.values().chain(callouts).chain(self.arrows.values()).chain(&self.dying).chain(ring) {
            run.draw(&mut particles, &mut meshes);
        }
        (particles, meshes)
    }

    fn tick_ring(&mut self, dt_ms: f32, units: &Units, stage: &impl MarkStage, view: View) {
        let target = units.player_target();
        let at = stage.point(target, POINT_RING).filter(|_| target != 0 && units.get(target).is_some());
        let Some(at) = at else {
            self.ring = None;
            return;
        };
        // The threat test (`FUN_14045bed0`) is `disposition`'s own; without a player the unit is neutral.
        let disposition = units.player().map_or(1, |p| units.disposition(p, target));
        let (radius, size) = stage.extent(target);
        let ring = Ring::of(disposition, radius, size);
        let old = self.ring.take().filter(|(unit, r, _)| (*unit, r.model) == (target, ring.model));
        let (_, ring, mut run) = old.unwrap_or_else(|| (target, ring, self.start(ring.model, 0)));
        run.root = StateValue::DEFAULT.under(&stage.overlay(target));
        if run.advance(dt_ms, at * Mat4::from_scale(Vec3::splat(ring.scale)), view, &mut self.loader) {
            self.ring = Some((target, ring, run));
        }
    }

    fn tick_arrows(&mut self, dt_ms: f32, units: &Units, (player, yaw): (Vec3, f32), view: View) {
        let views = units.hint_arrow_views();
        let mut old = std::mem::take(&mut self.arrows);
        for v in views {
            let (known, mut run) = match old.remove(&v.key) {
                Some(run) => (true, run),
                None => (false, Run { once: true, ..self.start(v.model.model(), 0) }),
            };
            let world = match v.model {
                NavArrow::Explorer | NavArrow::NearUnit => {
                    let at = player + Vec3::Y * ARROW_HEIGHT;
                    arrow_world(at, Vec3::from_array(v.target))
                }
                // It stays where the player stood.
                NavArrow::Destination if known => run.world,
                NavArrow::Destination => Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), player),
            };
            // Until its model is in, it must know its place too.
            run.world = world;
            if run.advance(dt_ms, world, view, &mut self.loader) {
                self.arrows.insert(v.key, run);
            } else {
                units.hint_arrow_ended(v.key);
            }
        }
        for (_, mut run) in old {
            if run.end() {
                self.dying.push(run);
            }
        }
        let loader = &mut self.loader;
        self.dying.retain_mut(|run| {
            let world = run.world;
            run.advance(dt_ms, world, view, loader)
        });
    }
}

/// Where the explorer's arrow is (`FUN_140486340`): a metre from `from` toward `to`, its +Z that way.
fn arrow_world(from: Vec3, to: Vec3) -> Mat4 {
    let mut world = facing(from, to).unwrap_or_else(|| {
        // Straight above or below: the client takes +X for the way up.
        let z = if to.y < from.y { Vec3::NEG_Y } else { Vec3::Y };
        let x = Vec3::X.cross(z);
        Mat4::from_cols(x.extend(0.0), z.cross(x).extend(0.0), z.extend(0.0), from.extend(1.0))
    });
    world.w_axis = (from + world.z_axis.truncate()).extend(1.0);
    world
}

/// The model matrix that puts a callout for the point `at` before the camera (module docs), `None` for a point that is
/// not before it.
fn callout_world(at: Vec3, camera: &CameraPose, aspect: f32) -> Option<Mat4> {
    let side = camera.forward.cross(camera.up).normalize_or(Vec3::X);
    let up = side.cross(camera.forward).normalize_or(Vec3::Y);
    let ahead = camera.forward.normalize_or(Vec3::NEG_Z);
    let to = at - camera.eye;
    let depth = to.dot(ahead);
    if depth <= 0.1 {
        return None;
    }
    let far = ((depth - FULL_SIZE_UP_TO) / (SMALLEST_FROM - FULL_SIZE_UP_TO)).clamp(0.0, 1.0);
    let size = 1.0 + (SMALLEST - 1.0) * far;
    // Half the picture's width at that depth is the model's unit.
    let half_width = (camera.fov_for_aspect(aspect) * 0.5).tan() * aspect * CALLOUT_DEPTH;
    let place = camera.eye + to * (CALLOUT_DEPTH / depth);
    let s = half_width * size;
    Some(Mat4::from_cols((side * s).extend(0.0), (up * s).extend(0.0), (-ahead * s).extend(0.0), place.extend(1.0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera() -> CameraPose {
        CameraPose { eye: Vec3::new(0.0, 2.0, 10.0), forward: Vec3::NEG_Z, up: Vec3::Y, fov_y: 1.0 }
    }

    #[test]
    fn a_ring_is_as_wide_as_its_unit() {
        // A Mystwing: `hitRadius` 4 at size 1, neutral until it is attacked.
        let ring = Ring::of(1, 4.0, 1.0);
        assert_eq!(ring.model, RINGS[1][1]);
        assert!((ring.scale - 4.0 / 1.983).abs() < 1e-5);
        assert_eq!(Ring::of(0, 1.204, 1.0), Ring { model: RINGS[0][0], scale: 1.0 });
        // The large one from its own radius on.
        let large = Ring::of(2, 8.498, 2.0);
        assert_eq!(large.model, RINGS[2][2]);
        assert!((large.scale - 1.0).abs() < 1e-5, "the point is twice as large already");
    }

    #[test]
    fn a_callout_is_over_its_unit_and_as_wide_as_the_screen_says() {
        let (cam, aspect) = (camera(), 16.0 / 9.0);
        let proj = Mat4::perspective_rh(cam.fov_for_aspect(aspect), aspect, 0.1, 1000.0) * cam.view();
        let at = Vec3::new(1.0, 3.0, 0.0);
        let world = callout_world(at, &cam, aspect).unwrap();
        let ndc = |p: Vec3| proj.project_point3(p).truncate();
        assert!((ndc(world.w_axis.truncate()) - ndc(at)).length() < 1e-4);
        // A unit of the model is half the screen's width, both ways.
        let right = ndc(world.transform_point3(Vec3::X)) - ndc(at);
        let up = ndc(world.transform_point3(Vec3::Y)) - ndc(at);
        assert!((right.x - 1.0).abs() < 1e-4 && (up.y - aspect).abs() < 1e-4, "{right} {up}");
    }

    #[test]
    fn a_callout_shrinks_far_off_and_is_not_behind_the_camera() {
        let cam = camera();
        let size = |z: f32| callout_world(Vec3::new(0.0, 2.0, z), &cam, 1.8).map(|m| m.x_axis.truncate().length());
        let near = size(0.0).unwrap();
        assert_eq!(size(-20.0), Some(near));
        assert!((size(-55.0).unwrap() / near - 0.75).abs() < 1e-4);
        assert!((size(-500.0).unwrap() / near - 0.5).abs() < 1e-4);
        assert_eq!(size(20.0), None);
    }

    #[test]
    fn the_arrow_points_the_way_a_metre_off() {
        let w = arrow_world(Vec3::new(1.0, 1.2, 1.0), Vec3::new(1.0, 1.2, 9.0));
        assert!((w.w_axis.truncate() - Vec3::new(1.0, 1.2, 2.0)).length() < 1e-5);
        assert!((w.z_axis.truncate() - Vec3::Z).length() < 1e-5);
        assert!((w.y_axis.truncate() - Vec3::Y).length() < 1e-5);
        let down = arrow_world(Vec3::ZERO, Vec3::new(0.0, -5.0, 0.0));
        assert!((down.w_axis.truncate() - Vec3::NEG_Y).length() < 1e-5);
    }
}
