//! The other units the server registers around the player, as the world draws them: where each stands and which
//! creature model it wears (`spec/rules/creature-presentation.md` §2).
//!
//! - 0x0262 RegisterWorldUnit carries the unit's `Creature2` row (in its kind body) and the `Creature2DisplayInfo`
//!   row the server picked (`display_info_id`, packet `+0x118`, stored at unit `+0xd08` by `FUN_14047c210`); its
//!   entity commands (`entries_98`) place it. 0x0905 UnitModelUpdate changes the display, 0x0638 UnitCommands
//!   move and turn the unit, and 0x0355 UnitDestroy removes it. A world change forgets every unit.
//! - The model is the display row's `assetPath` (the `Creature2DisplayInfo` route of `FUN_140466ec0` /
//!   `FUN_1401dab50`), its submeshes gated by the row's `modelMeshId00..15`, at scale `Creature2.modelScale *
//!   Creature2DisplayInfo.scale` (`FUN_14047a940`).
//! - The facing is `SetRotation`'s `x`, the yaw (0 faces −z, `spec/protocol/_STRUCTS.md`), turned like the player's
//!   figure (the model faces +z).
//!
//! **PROVISIONAL**, not done yet: the display row's texture overrides (`assetTexture00..05` /
//! `modelTextureId00..05`) and skin FX; outfits and item visuals (`Creature2OutfitInfo`, `Visual16` entries);
//! humanoid NPCs and players, whose display has no `assetPath` (the `Race.tbl` rig and costume route); pitch and
//! roll from `SetRotation`'s `y` / `z` for the kinds that apply them; movement between commands (velocities,
//! position keys, paths), so a unit jumps to each new position; the hover and fly ground offsets; each unit's own
//! animation (every unit of a model plays the model's idle loop); and the AOI fade.

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver};

use glam::{Mat4, Quat, Vec3};
use openstar_lua::registered_creature_id;
use openstar_net::NetEvent;
use openstar_protocol::wire::{AnyMessage, EntityCommand, EntityCommandBody};
use openstar_vfs::FileSystem;

const CREATURE2: &str = "ClientData://DB/Creature2.tbl";
const DISPLAY_INFO: &str = "ClientData://DB/Creature2DisplayInfo.tbl";

/// `unit_kind`s never drawn: `HiddenSpell` (21, an invisible caster), `Trigger` (22, a volume) and `Camera` (28).
const UNDRAWN_KINDS: [u32; 3] = [21, 22, 28];

/// What the world draws of a `Creature2DisplayInfo` row.
#[derive(Debug, Clone, PartialEq)]
pub struct DisplayModel {
    /// `assetPath`.
    pub path: String,
    /// `scale`.
    pub scale: f32,
    /// `modelMeshId00..15`, the non-zero ones: the geoset keys switched on.
    pub mesh_keys: Vec<u16>,
}

/// `Creature2DisplayInfo` rows with a model, and `Creature2.modelScale` by id.
#[derive(Debug, Default)]
pub struct DisplayTables {
    pub displays: HashMap<u32, DisplayModel>,
    pub creature_scales: HashMap<u32, f32>,
}

impl DisplayTables {
    pub fn load(fs: &FileSystem) -> DisplayTables {
        let mut out = DisplayTables::default();
        if let Some(t) = crate::units::table(fs, DISPLAY_INFO) {
            let mesh: Vec<usize> = (0..16).filter_map(|i| t.column_index(&format!("modelMeshId{i:02}"))).collect();
            if let Some([id, path, scale]) = crate::units::columns(&t, DISPLAY_INFO, ["ID", "assetPath", "scale"]) {
                for r in 0..t.row_count {
                    let asset = t.str(r, path);
                    if asset.is_empty() {
                        continue;
                    }
                    let mesh_keys = mesh.iter().map(|&c| t.u32(r, c) as u16).filter(|&k| k != 0).collect();
                    out.displays.insert(t.u32(r, id), DisplayModel { path: asset, scale: t.f32(r, scale), mesh_keys });
                }
            }
        }
        if let Some(t) = crate::units::table(fs, CREATURE2) {
            if let Some([id, scale]) = crate::units::columns(&t, CREATURE2, ["ID", "modelScale"]) {
                out.creature_scales = (0..t.row_count).map(|r| (t.u32(r, id), t.f32(r, scale))).collect();
            }
        }
        log::info!("entities: {} creature displays with a model", out.displays.len());
        out
    }

    /// The model key, path, mesh keys and scale a unit of `creature_id` with `display_id` is drawn with.
    fn resolve(&self, creature_id: u32, display_id: u32) -> Option<(&DisplayModel, f32)> {
        let display = self.displays.get(&display_id)?;
        let creature = self.creature_scales.get(&creature_id).copied().unwrap_or(1.0);
        Some((display, creature * display.scale))
    }
}

/// What every display model key starts with.
pub const MODEL_KEY_PREFIX: &str = "display:";

/// The streamer key a display's model loads under: one per display row, since its mesh keys gate the model.
pub fn model_key(display_id: u32) -> String {
    format!("{MODEL_KEY_PREFIX}{display_id}")
}

/// One registered unit.
#[derive(Debug, Clone, Copy)]
struct Entity {
    kind: u32,
    creature_id: u32,
    display_id: u32,
    position: Option<Vec3>,
    yaw: f32,
}

/// The units to draw, kept in step with the server's messages.
pub struct Entities {
    player: Option<u32>,
    units: HashMap<u32, Entity>,
    tables: Option<DisplayTables>,
    pending_tables: Option<Receiver<DisplayTables>>,
}

impl Entities {
    /// Reads the display tables on a background thread; units are tracked meanwhile and drawn once they arrive.
    pub fn new(fs: std::sync::Arc<FileSystem>) -> Entities {
        let (tx, rx) = mpsc::channel();
        let spawned = std::thread::Builder::new().name("display-tables".into()).spawn(move || {
            let _ = tx.send(DisplayTables::load(&fs));
        });
        if let Err(e) = spawned {
            log::warn!("entities: cannot read the display tables: {e}");
        }
        Entities { player: None, units: HashMap::new(), tables: None, pending_tables: Some(rx) }
    }

    /// With the tables given (tests).
    #[cfg(test)]
    pub fn with_tables(tables: DisplayTables) -> Entities {
        Entities { player: None, units: HashMap::new(), tables: Some(tables), pending_tables: None }
    }

    pub fn on_net_event(&mut self, ev: &NetEvent) {
        match ev {
            NetEvent::ChangeWorld(_) => self.units.clear(),
            NetEvent::PlayerUnit(u) => {
                self.player = Some(*u);
                self.units.remove(u);
            }
            NetEvent::EntityCommand(c) => {
                if let Some(e) = self.units.get_mut(&c.unit_id) {
                    e.apply(&c.commands);
                }
            }
            NetEvent::Message(m) => self.on_message(m),
            _ => {}
        }
    }

    fn on_message(&mut self, m: &AnyMessage) {
        match m {
            AnyMessage::RegisterWorldUnit(r) if Some(r.unit_id) != self.player => {
                let kind = r.kind_body_08.tag();
                let mut e = Entity {
                    kind,
                    creature_id: registered_creature_id(&r.kind_body_08),
                    display_id: r.field_118,
                    position: None,
                    yaw: 0.0,
                };
                e.apply(&r.entries_98);
                self.units.insert(r.unit_id, e);
            }
            AnyMessage::UnitModelUpdate(u) => {
                if let Some(e) = self.units.get_mut(&u.unit_id) {
                    e.display_id = u.display_info_id;
                    if u.creature_id != 0 {
                        e.creature_id = u.creature_id;
                    }
                }
            }
            AnyMessage::UnitDestroy(d) => {
                self.units.remove(&d.unit_id);
            }
            _ => {}
        }
    }

    /// Picks up the display tables once they are read; true when they just arrived.
    pub fn poll_tables(&mut self) -> bool {
        let Some(rx) = &self.pending_tables else { return false };
        match rx.try_recv() {
            Ok(t) => {
                self.tables = Some(t);
                self.pending_tables = None;
                true
            }
            Err(mpsc::TryRecvError::Empty) => false,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.pending_tables = None;
                false
            }
        }
    }

    /// The display rows the drawn units use: `(key, path, mesh keys)`, one per display.
    pub fn models(&self) -> Vec<(String, String, Vec<u16>)> {
        let Some(tables) = &self.tables else { return Vec::new() };
        let mut ids: Vec<u32> = self.units.values().filter(|e| e.drawn()).map(|e| e.display_id).collect();
        ids.sort_unstable();
        ids.dedup();
        ids.into_iter()
            .filter_map(|id| tables.displays.get(&id).map(|d| (model_key(id), d.path.clone(), d.mesh_keys.clone())))
            .collect()
    }

    /// Each drawn unit's model key and model-to-world transform.
    pub fn placements(&self) -> Vec<(String, Mat4)> {
        let Some(tables) = &self.tables else { return Vec::new() };
        self.units
            .values()
            .filter(|e| e.drawn())
            .filter_map(|e| {
                let position = e.position?;
                let (_, scale) = tables.resolve(e.creature_id, e.display_id)?;
                let world = Mat4::from_scale_rotation_translation(
                    Vec3::splat(scale.max(0.001)),
                    Quat::from_rotation_y(e.yaw + std::f32::consts::PI),
                    position,
                );
                Some((model_key(e.display_id), world))
            })
            .collect()
    }

    /// Units registered (drawn or not).
    pub fn len(&self) -> usize {
        self.units.len()
    }
}

impl Entity {
    fn drawn(&self) -> bool {
        self.display_id != 0 && !UNDRAWN_KINDS.contains(&self.kind)
    }

    /// The last `SetPosition` and `SetRotation` in `commands`.
    fn apply(&mut self, commands: &[EntityCommand]) {
        for c in commands {
            match &c.body {
                EntityCommandBody::SetPosition(p) => self.position = Some(Vec3::new(p.x, p.y, p.z)),
                EntityCommandBody::SetRotation(r) => self.yaw = r.x,
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_protocol::commands::{set_position, set_rotation};
    use openstar_protocol::wire::{
        RegisterUnitKindBody, RegisterUnitRecordOnly, RegisterWorldUnit, UnitCommands, UnitDestroy,
    };

    fn tables() -> DisplayTables {
        let display = DisplayModel { path: "Art\\Creature\\Dagun\\Dagun.m3".into(), scale: 2.0, mesh_keys: vec![74] };
        DisplayTables {
            displays: HashMap::from([(21312, display)]),
            creature_scales: HashMap::from([(500, 1.5)]),
        }
    }

    fn register(unit_id: u32, display: u32, at: [f32; 3]) -> NetEvent {
        let m = RegisterWorldUnit {
            unit_id,
            kind_body_08: RegisterUnitKindBody::Chest(RegisterUnitRecordOnly { creature_record_id: 500 }),
            entries_98: vec![set_position(at, false), set_rotation([0.5, 0.0, 0.0], false)],
            field_118: display,
            ..Default::default()
        };
        NetEvent::Message(Box::new(AnyMessage::RegisterWorldUnit(m)))
    }

    #[test]
    fn registered_units_are_placed_with_their_display() {
        let mut e = Entities::with_tables(tables());
        e.on_net_event(&register(7, 21312, [1.0, 2.0, 3.0]));
        // No model for display 9: tracked, not drawn.
        e.on_net_event(&register(8, 9, [0.0; 3]));
        assert_eq!(e.len(), 2);
        assert_eq!(e.models(), [("display:21312".to_string(), "Art\\Creature\\Dagun\\Dagun.m3".to_string(), vec![74])]);
        let p = e.placements();
        assert_eq!(p.len(), 1);
        let (scale, rot, pos) = p[0].1.to_scale_rotation_translation();
        assert!((scale - Vec3::splat(3.0)).length() < 1e-5, "{scale}");
        assert!((pos - Vec3::new(1.0, 2.0, 3.0)).length() < 1e-5);
        assert!((rot.angle_between(Quat::from_rotation_y(0.5 + std::f32::consts::PI))) < 1e-4);

        let cmd = UnitCommands { unit_id: 7, commands: vec![set_position([5.0, 6.0, 7.0], true)], ..Default::default() };
        e.on_net_event(&NetEvent::EntityCommand(cmd));
        assert!((e.placements()[0].1.w_axis.truncate() - Vec3::new(5.0, 6.0, 7.0)).length() < 1e-5);

        let destroy = AnyMessage::UnitDestroy(UnitDestroy { unit_id: 7, ..Default::default() });
        e.on_net_event(&NetEvent::Message(Box::new(destroy)));
        assert!(e.placements().is_empty());
    }

    #[test]
    fn the_player_is_not_drawn_here() {
        let mut e = Entities::with_tables(tables());
        e.on_net_event(&NetEvent::PlayerUnit(7));
        e.on_net_event(&register(7, 21312, [0.0; 3]));
        assert!(e.placements().is_empty());
    }
}
