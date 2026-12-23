//! The server's spell messages as animations (`spec/rules/spell-animation.md`): 0x07FF SpellStart and 0x07FD
//! SpellStartOwn play what the spell does when its cast starts, 0x07F4 SpellGo when it goes off, and 0x07F9, 0x07FA
//! and 0x07FE end what the cast kept going. [`openstar_rules::spell_visual`] picks the sequences from the tables,
//! here they are fitted to each unit (its weapon, the attacker's side), and [`crate::scene::Scene::play_actions`]
//! plays them. The effect models it holds at the units' attachment points or puts in the world go to
//! [`crate::spell_fx`], and the
//! missiles it launches ([`openstar_rules::missile`]) to [`crate::spell_missile`].
//! The effects' sounds go with them ([`CastSound`]), which [`crate::unit_sound`] plays; the missiles sound as they fly.
//!
//! The crowd-control states of the units show their effects the same way ([`CastAnimations::sync_cc`],
//! [`openstar_rules::cc_visual`]).
//!
//! In an offline world `OPENSTAR_WORLD_CAST=<Spell4 id> [miss]` casts that spell on the player over and over (with
//! `miss` it hits nobody), and
//! `OPENSTAR_WORLD_CC=<CCStates id> [<Spell4Effects id>]` holds that state on them, as that spell effect shows it.
//!
//! [`openstar_rules::spell_visual`]: openstar_lua::openstar_rules::spell_visual
//! [`openstar_rules::missile`]: openstar_lua::openstar_rules::missile
//! [`openstar_rules::cc_visual`]: openstar_lua::openstar_rules::cc_visual

use std::collections::{BTreeMap, HashMap};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::time::Instant;

use glam::{Mat4, Vec3};
use openstar_lua::openstar_rules::spell_visual::{
    self, BonePriorities, HitTarget, ModelPlay, SequencePlay, SequenceRemap, SoundPlay, SpellVisualTables, SpellVisuals,
    VisualCast, VisualPlay, WorldAt, WorldModelPlay,
};
use openstar_lua::openstar_rules::missile::{self, CastStage, End, LaunchCast, MissileRow, SpellMissiles, TelegraphPlace};
use openstar_lua::openstar_rules::{CcVisuals, SpellCast, SpellCasts};
use openstar_lua::Units;
use openstar_protocol::wire::generated::structs::{SpellPositionA, SpellPositionB};
use openstar_protocol::wire::AnyMessage;
use openstar_vfs::FileSystem;

use crate::play::sequence_chain;
use crate::scene::{ActionCommand, ActionPlay, EventDelay};
use crate::spell_fx::{facing, WorldPlace};
use crate::spell_missile::{Anchor, MissileCommand};
use crate::units::table;

const SPELL4: &str = "ClientData://DB/Spell4.tbl";
const SPELL4_BASE: &str = "ClientData://DB/Spell4Base.tbl";
const SPELL4_TARGET_MECHANICS: &str = "ClientData://DB/Spell4TargetMechanics.tbl";
const SPELL4_VISUAL: &str = "ClientData://DB/Spell4Visual.tbl";
const SPELL4_VISUAL_GROUP: &str = "ClientData://DB/Spell4VisualGroup.tbl";
const VISUAL_EFFECT: &str = "ClientData://DB/VisualEffect.tbl";
const MODEL_SEQUENCE: &str = "ClientData://DB/ModelSequence.tbl";
const SEQUENCE_BY_WEAPON: &str = "ClientData://DB/ModelSequenceByWeapon.tbl";
const BONE_PRIORITY: &str = "ClientData://DB/ModelBonePriority.tbl";
const CC_STATES: &str = "ClientData://DB/CCStates.tbl";
const SPELL4_EFFECTS: &str = "ClientData://DB/Spell4Effects.tbl";
const CLIENT_MISSILE: &str = "ClientData://DB/Spell4ClientMissile.tbl";
const AOE_CONSTRAINTS: &str = "ClientData://DB/Spell4AoeTargetConstraints.tbl";

/// The demo cast's id, and how long it rests between casts: long enough for the weapon to be sheathed.
pub const DEMO_CAST: u32 = u32::MAX;
const DEMO_REST_MS: u32 = 6000;

/// The tables behind the spells' animations.
#[derive(Default)]
struct Tables {
    visuals: SpellVisuals,
    remap: SequenceRemap,
    bones: BonePriorities,
    /// `ModelSequence.flag` by id, where not 0.
    flags: HashMap<u16, u32>,
    /// The missiles the spells launch.
    missiles: SpellMissiles,
    /// The effects of the crowd-control states.
    cc: CcVisuals,
    /// The demo's spell.
    demo: Option<(u32, SpellCast)>,
}

impl Tables {
    fn load(fs: &FileSystem, demo: Option<u32>) -> Option<Tables> {
        let started = Instant::now();
        let (spell4, spell4_base) = (table(fs, SPELL4)?, table(fs, SPELL4_BASE)?);
        let (visual_group, visual, effect) =
            (table(fs, SPELL4_VISUAL_GROUP)?, table(fs, SPELL4_VISUAL)?, table(fs, VISUAL_EFFECT)?);
        let (by_weapon, priorities) = (table(fs, SEQUENCE_BY_WEAPON)?, table(fs, BONE_PRIORITY)?);
        let read = || -> Result<Tables, openstar_lua::openstar_rules::Error> {
            let demo = match (demo, table(fs, SPELL4_TARGET_MECHANICS)) {
                (Some(id), Some(mechanics)) => {
                    SpellCasts::from_tbls(&spell4, &spell4_base, &mechanics)?.get(id).map(|s| (id, *s))
                }
                _ => None,
            };
            Ok(Tables {
                visuals: SpellVisuals::from_tbls(SpellVisualTables {
                    spell4: &spell4, spell4_base: &spell4_base, visual_group: &visual_group, visual: &visual,
                    effect: &effect,
                })?,
                remap: SequenceRemap::from_tbl(&by_weapon)?,
                bones: BonePriorities::from_tbl(&priorities)?,
                flags: HashMap::new(),
                missiles: SpellMissiles::default(),
                cc: CcVisuals::default(),
                demo,
            })
        };
        let mut tables = read().map_err(|e| log::warn!("spell animations: {e}")).ok()?;
        if let Some(t) = table(fs, MODEL_SEQUENCE) {
            if let Some([id, flag]) = crate::units::columns(&t, MODEL_SEQUENCE, ["ID", "flag"]) {
                let rows = (0..t.row_count).map(|r| (t.u32(r, id) as u16, t.u32(r, flag)));
                tables.flags = rows.filter(|&(_, flag)| flag != 0).collect();
            }
        }
        tables.missiles = table(fs, CLIENT_MISSILE)
            .zip(table(fs, AOE_CONSTRAINTS))
            .and_then(|(rows, aoe)| SpellMissiles::from_tbls(&spell4, &rows, &aoe).map_err(|e| log::warn!("spell missiles: {e}")).ok())
            .unwrap_or_default();
        if let (Some(states), Some(effects)) = (table(fs, CC_STATES), table(fs, SPELL4_EFFECTS)) {
            match CcVisuals::from_tbls(&states, &effects) {
                Ok(cc) => tables.cc = cc,
                Err(e) => log::warn!("crowd-control effects: {e}"),
            }
        }
        log::info!("spell animations: {} spells play a sequence, a model or a sound, {} launch missiles, read in {:.1?}",
            tables.visuals.len(), tables.missiles.len(), started.elapsed());
        Some(tables)
    }
}

/// What the units say of themselves when a spell plays on them.
pub trait Stage {
    /// The weapon class a unit holds (`FUN_1401e0b40`), 0 for none.
    fn weapon_class(&self, unit: u32) -> u32;
    /// Where a unit stands and its facing.
    fn place(&self, unit: u32) -> Option<(Vec3, f32)>;
    /// The normal of the ground under `at` (a unit's `+0x1740`); straight up where there is none.
    fn ground_normal(&self, _at: Vec3) -> Vec3 {
        Vec3::Y
    }
    fn player(&self) -> Option<u32>;
    /// `ModelSequence.FallBackID` by id.
    fn fallbacks(&self) -> &HashMap<u16, u16>;
    /// Whether `unit` rolls out of a knockdown or waits after it (`SetState` 0x38000).
    fn rolling(&self, _unit: u32) -> bool {
        false
    }
}

#[derive(Debug, Clone, Copy)]
struct Live {
    cast: VisualCast,
    spell: SpellCast,
    seed: u16,
    /// The cast's phase (`cast + 0x1b0`): the last `0x07F4.phase`, −1 before any.
    phase: i32,
    /// Where it started and its yaw (`cast + 0x160`, `+ 0x170`).
    at: Vec3,
    yaw: f32,
}

/// Where a cast recorded one of its units (`SpellPositionA`, `cast + 0x350`).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Recorded {
    at: Vec3,
    yaw: f32,
    /// The unit that position is relative to (`+0x18`), 0 for none.
    platform: u32,
}

/// The telegraph places a message gives a cast.
fn telegraph_places(cast: u32, places: &[SpellPositionB]) -> impl Iterator<Item = ((u32, u16, u32), TelegraphPlace)> + '_ {
    places.iter().map(move |p| {
        let at = [p.position.x, p.position.y, p.position.z];
        ((cast, p.key, p.unit_id), TelegraphPlace { id: p.key.into(), flags: p.flags.into(), at })
    })
}

/// The telegraphs `cast` placed, in the client's order (its map's).
fn placed_by(all: &TelegraphPlaces, cast: u32) -> Vec<TelegraphPlace> {
    all.range((cast, 0, 0)..=(cast, u16::MAX, u32::MAX)).map(|(_, &p)| p).collect()
}

impl From<&SpellPositionA> for Recorded {
    fn from(p: &SpellPositionA) -> Recorded {
        Recorded { at: Vec3::new(p.position.x, p.position.y, p.position.z), yaw: p.yaw, platform: p.unknown_18 }
    }
}

/// The places the casts in progress recorded, by casting id and unit.
type Places = HashMap<(u32, u32), Recorded>;

/// The telegraphs the casts in progress placed (`cast + 0x378`), by casting id, then `TelegraphDamage` id and unit.
type TelegraphPlaces = BTreeMap<(u32, u16, u32), TelegraphPlace>;

/// What a cast does to the sounds of its units.
#[derive(Debug, Clone, PartialEq)]
pub enum CastSound {
    Play(Box<FittedSound>),
    /// Ends what it plays until it is stopped.
    Stop { cast: u32 },
}

/// The sounds of one of a cast's effects.
#[derive(Debug, Clone, PartialEq)]
pub struct FittedSound {
    pub cast: u32,
    pub caster: u32,
    pub play: SoundPlay,
    /// The model event it waits for.
    pub event: Option<EventDelay>,
    pub seed: u16,
}

/// The demo: whether its cast has gone off yet, and when its next step is due.
struct Demo {
    going: bool,
    /// It hits nobody, as a cast with no target does.
    misses: bool,
    at: Instant,
    step: Option<DemoStep>,
}

/// What the demo cast did this frame, for its telegraphs ([`crate::telegraph`]).
#[derive(Debug, Clone, Copy)]
pub enum DemoStep {
    Start(u32, SpellCast),
    Go,
}

/// What a cast does with an effect model ([`crate::spell_fx`]).
#[derive(Debug, Clone, PartialEq)]
pub enum EffectCommand {
    Play {
        cast: u32,
        play: ModelPlay,
        /// The caster's animation event that adds to the delay.
        event: Option<EventDelay>,
        seed: u16,
    },
    /// Put a model in the world (`VisualEffect` type 6).
    Place {
        cast: u32,
        play: ModelPlay,
        place: WorldPlace,
        event: Option<EventDelay>,
        seed: u16,
    },
    /// The cast ended: its effects that last until then end (`FUN_14053ff40`).
    Stop { cast: u32 },
    /// All it plays ends, what has a duration of its own too: a crowd-control state is over.
    End { cast: u32 },
}

/// One cause of a crowd-control state on a unit and what it plays (the record `FUN_14045d440` adds, whose `+0x30..`
/// hold the effects).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CcPlay {
    unit: u32,
    state: u8,
    instance_id: u32,
    /// What its commands name in place of a cast.
    key: u32,
}

/// The keys of the crowd-control states count down from here; the server's cast ids are taken never to come near.
const FIRST_CC_KEY: u32 = DEMO_CAST - 1;

/// The casts in progress, and what they have to play.
pub struct CastAnimations {
    tables: Option<Tables>,
    pending: Option<Receiver<Option<Tables>>>,
    casts: HashMap<u32, Live>,
    places: Places,
    telegraphs: TelegraphPlaces,
    commands: Vec<ActionCommand>,
    sounds: Vec<CastSound>,
    effects: Vec<EffectCommand>,
    missiles: Vec<MissileCommand>,
    demo: Demo,
    /// The crowd-control states showing, and the next one's key.
    cc: Vec<CcPlay>,
    next_cc_key: u32,
    /// `OPENSTAR_WORLD_CC`: the state held on the offline player and the spell effect it shows as, until it plays.
    held_cc: Option<(u8, u32)>,
}

impl CastAnimations {
    /// Reads the tables on a background thread; casts before they arrive play nothing.
    pub fn new(fs: Arc<FileSystem>, offline: bool) -> CastAnimations {
        let demo = std::env::var("OPENSTAR_WORLD_CAST").ok().filter(|_| offline).and_then(|s| {
            let (id, miss) = s.trim().strip_suffix("miss").map_or((s.trim(), false), |id| (id.trim(), true));
            let id = id.parse().map_err(|_| log::warn!("OPENSTAR_WORLD_CAST={s}: expected <Spell4 id> [miss]")).ok()?;
            Some((id, miss))
        });
        let (demo, demo_misses) = demo.map_or((None, false), |(id, miss)| (Some(id), miss));
        let (tx, rx) = mpsc::channel();
        let spawned = std::thread::Builder::new().name("spell-animations".into()).spawn(move || {
            let _ = tx.send(Tables::load(&fs, demo));
        });
        if let Err(e) = spawned {
            log::warn!("spell animations: cannot read the tables: {e}");
        }
        let held_cc = std::env::var("OPENSTAR_WORLD_CC").ok().filter(|_| offline).and_then(|s| {
            let mut words = s.split_whitespace();
            let state = words.next().and_then(|w| w.parse().ok());
            let effect = words.next().map_or(Some(0), |w| w.parse().ok());
            let held = state.zip(effect);
            if held.is_none() {
                log::warn!("OPENSTAR_WORLD_CC={s}: expected <CCStates id> [<Spell4Effects id>]");
            }
            held
        });
        let mut casts = CastAnimations { held_cc, ..CastAnimations::waiting(Some(rx)) };
        casts.demo.misses = demo_misses;
        casts
    }

    /// No casts, and no tables that will arrive.
    #[cfg(test)]
    pub fn without_tables() -> CastAnimations {
        CastAnimations::waiting(None)
    }

    fn waiting(pending: Option<Receiver<Option<Tables>>>) -> CastAnimations {
        CastAnimations {
            tables: None,
            pending,
            casts: HashMap::new(),
            places: Places::new(),
            telegraphs: TelegraphPlaces::new(),
            commands: Vec::new(),
            sounds: Vec::new(),
            effects: Vec::new(),
            missiles: Vec::new(),
            demo: Demo { going: false, misses: false, at: Instant::now(), step: None },
            cc: Vec::new(),
            next_cc_key: FIRST_CC_KEY,
            held_cc: None,
        }
    }

    /// Forget every cast (a world change).
    pub fn clear(&mut self) {
        self.casts.clear();
        self.places.clear();
        self.telegraphs.clear();
        self.commands.clear();
        self.sounds.clear();
        self.effects.clear();
        self.missiles.clear();
        self.cc.clear();
    }

    /// Take a spell message, once `units` has applied it.
    pub fn on_message(&mut self, m: &AnyMessage, units: &Units, stage: &dyn Stage) {
        match m {
            AnyMessage::SpellStart(s) => self.server_start(s.casting_id, (&s.positions_a, &s.positions_b), units, stage),
            AnyMessage::SpellStartOwn(s) => self.server_start(s.casting_id, (&s.positions_a, &s.positions_b), units, stage),
            AnyMessage::SpellGo(g) => {
                let targets: Vec<HitTarget> = g
                    .targets
                    .iter()
                    .map(|t| HitTarget { unit: t.unit_id, flags: t.flags, hit_kind: t.hit_kind })
                    .collect();
                if self.casts.contains_key(&g.casting_id) {
                    self.places.extend(g.positions_a.iter().map(|p| ((g.casting_id, p.unit_id), p.into())));
                    self.telegraphs.extend(telegraph_places(g.casting_id, &g.positions_b));
                }
                self.go(g.casting_id, g.phase, &targets, stage);
            }
            AnyMessage::SpellFinish(f) => self.finish(f.casting_id),
            AnyMessage::SpellFinishWithReason(f) => self.finish(f.casting_id),
            AnyMessage::SpellFailed(f) => self.finish(f.casting_id),
            // `FUN_14045ec90` ends the casts of a unit that dies.
            AnyMessage::UnitHealth(h) => self.unit_changed(h.unit_id, units),
            AnyMessage::UnitDeathState(d) => self.unit_changed(d.unit_id, units),
            AnyMessage::UnitDestroy(d) => self.finish_all_of(d.unit_id),
            _ => {}
        }
        // A crowd-control state starts with its message or its effect, whichever comes last, and ends with its
        // message or its unit.
        match m {
            AnyMessage::SpellGo(g) => g.targets.iter().for_each(|t| self.sync_cc(t.unit_id, units, stage)),
            AnyMessage::SpellTargetAdded(t) => self.sync_cc(t.target.unit_id, units, stage),
            AnyMessage::UnitCCStateSet(s) => self.sync_cc(s.unit_id, units, stage),
            AnyMessage::UnitCCStateRemove(r) => self.sync_cc(r.unit_id, units, stage),
            AnyMessage::RegisterWorldUnit(r) => self.sync_cc(r.unit_id, units, stage),
            AnyMessage::UnitDestroy(d) => self.sync_cc(d.unit_id, units, stage),
            _ => {}
        }
    }

    /// Show the crowd-control states `unit` is in: the effects of each cause that is new start, those of each that is
    /// gone end (`FUN_14045d440`; 0x0880).
    ///
    /// The state's effects end two ways (`FUN_14045d9c0`): on a unit that rolls out of the knockdown by the handle's
    /// `+0x28(0, 1)`, on any other by its `+0x20`. **PROVISIONAL**: neither was read. The second ends them as a cast's
    /// do, those with a duration of their own too; the first is taken to drop them at once, so that the figure rolls
    /// and does not get up.
    fn sync_cc(&mut self, unit: u32, units: &Units, stage: &dyn Stage) {
        let now = units.get(unit).map(|u| u.cc.clone()).unwrap_or_default();
        let is = |p: &CcPlay, state, instance_id| p.unit == unit && (p.state, p.instance_id) == (state, instance_id);
        let (commands, effects, sounds) = (&mut self.commands, &mut self.effects, &mut self.sounds);
        let rolling = stage.rolling(unit);
        self.cc.retain(|p| {
            let keep = p.unit != unit || now.iter().any(|e| is(p, e.state, e.instance_id));
            if !keep {
                commands.push(if rolling { ActionCommand::Cut { cast: p.key } } else { ActionCommand::End { cast: p.key } });
                sounds.push(CastSound::Stop { cast: p.key });
                effects.push(EffectCommand::End { cast: p.key });
            }
            keep
        });
        for e in now {
            if self.cc.iter().any(|p| is(p, e.state, e.instance_id)) {
                continue;
            }
            // The effect names the `Spell4Effects` row whose data bits replace the state's effects.
            let effect_id = units.cast(e.casting_id).and_then(|c| {
                let on_unit = c.targets.iter().filter(|t| t.unit == unit).flat_map(|t| &t.effects);
                on_unit.into_iter().find(|x| x.instance_id == e.instance_id).map(|x| x.effect_id)
            });
            self.start_cc(unit, e.state, e.instance_id, effect_id.unwrap_or(0), stage);
        }
    }

    fn start_cc(&mut self, unit: u32, state: u8, instance_id: u32, spell4_effect_id: u32, stage: &dyn Stage) {
        let key = self.next_cc_key;
        self.next_cc_key = self.next_cc_key.wrapping_sub(1);
        self.cc.push(CcPlay { unit, state, instance_id, key });
        let Some(t) = &self.tables else { return };
        let ids: Vec<u32> = t.cc.effects(state, spell4_effect_id).collect();
        log::debug!("unit {unit}: crowd-control state {state} (effect {spell4_effect_id}) starts");
        self.start_effects(key, unit, &ids, stage);
    }

    /// Start `VisualEffect` `id` on `unit` by itself (`FUN_1405787d0`), until the unit is gone. Its key, which its
    /// commands name in place of a cast.
    pub fn start_effect_on(&mut self, unit: u32, id: u32, stage: &dyn Stage) -> u32 {
        let key = self.next_cc_key;
        self.next_cc_key = self.next_cc_key.wrapping_sub(1);
        self.start_effects(key, unit, &[id], stage);
        key
    }

    fn start_effects(&mut self, key: u32, unit: u32, ids: &[u32], stage: &dyn Stage) {
        let Some(t) = &self.tables else { return };
        let controlled = Some(unit) == stage.player();
        let plays: Vec<_> = ids.iter().flat_map(|&id| t.visuals.effect_on(id, unit, controlled)).collect();
        log::debug!("unit {unit}: visual effects {ids:?} start, {} plays", plays.len());
        // No cast stands behind it: nobody attacks, and nothing waits for a caster's animation.
        let seed = (key.wrapping_mul(0x9e37_79b9) >> 16) as u16;
        let live =
            Live { cast: VisualCast::default(), spell: SpellCast::default(), seed, phase: -1, at: Vec3::ZERO, yaw: 0.0 };
        t.dispatch(key, &live, plays, &self.places, stage, (&mut self.commands, &mut self.effects, &mut self.sounds));
    }

    /// Start `OPENSTAR_WORLD_CC`'s state once the tables are read; `stage` has the player's figure drawn.
    pub fn hold_demo_cc(&mut self, stage: &dyn Stage) {
        let Some(player) = stage.player().filter(|_| self.tables.is_some()) else { return };
        if let Some((state, effect)) = self.held_cc.take() {
            self.start_cc(player, state, 0, effect, stage);
        }
    }

    fn server_start(
        &mut self,
        casting_id: u32,
        (places, telegraphs): (&[SpellPositionA], &[SpellPositionB]),
        units: &Units,
        stage: &dyn Stage,
    ) {
        let Some(cast) = units.cast(casting_id) else { return };
        let visual = VisualCast {
            spell4_id: cast.spell4_id,
            caster: cast.caster,
            target: cast.target,
            executions: 0,
            local: Some(cast.caster) == stage.player(),
        };
        let Some(spell) = units.spells().get(cast.spell4_id).copied() else { return };
        let at = (Vec3::from_array(cast.position), cast.yaw);
        let places = places.iter().map(|p| (p.unit_id, p.into())).collect();
        self.start(casting_id, visual, spell, (at, places, telegraph_places(casting_id, telegraphs).collect()), stage);
    }

    /// Start a cast from the place and yaw it was cast at, with the units' places it recorded.
    fn start(
        &mut self,
        casting_id: u32,
        cast: VisualCast,
        spell: SpellCast,
        ((at, yaw), places, telegraphs): ((Vec3, f32), Vec<(u32, Recorded)>, TelegraphPlaces),
        stage: &dyn Stage,
    ) {
        // A cast id used again: the old cast's effects end (`FUN_140540c10`).
        self.finish(casting_id);
        // The client draws the seed at random for each cast; the id, stirred, does as well.
        let seed = (casting_id.wrapping_mul(0x9e37_79b9) >> 16) as u16;
        let live = Live { cast, spell, seed, phase: -1, at, yaw };
        self.casts.insert(casting_id, live);
        self.places.extend(places.into_iter().map(|(unit, p)| ((casting_id, unit), p)));
        self.telegraphs.extend(telegraphs);
        let Some(t) = &self.tables else { return };
        let plays = t.visuals.start(&spell, &cast);
        log::debug!("cast {casting_id}: spell {} by {} at {} starts, {} plays", cast.spell4_id, cast.caster,
            cast.target, plays.len());
        let out = (&mut self.commands, &mut self.effects, &mut self.sounds);
        t.dispatch(casting_id, &live, plays, &self.places, stage, out);
        let telegraphs = placed_by(&self.telegraphs, casting_id);
        t.launch(casting_id, &live, CastStage::Start, (&[], &telegraphs), stage, &mut self.missiles);
    }

    fn go(&mut self, casting_id: u32, phase: u8, targets: &[HitTarget], stage: &dyn Stage) {
        let Some(live) = self.casts.get_mut(&casting_id) else { return };
        live.cast.executions += 1;
        live.phase = i32::from(phase);
        let live = *live;
        if SpellVisuals::go_ends_loops(&live.spell) {
            self.commands.push(ActionCommand::Stop { cast: casting_id });
            self.sounds.push(CastSound::Stop { cast: casting_id });
        }
        let Some(t) = &self.tables else { return };
        let plays = t.visuals.go(&live.spell, &live.cast, phase, targets);
        log::debug!("cast {casting_id}: goes ({}), {} targets, {} plays", live.cast.executions, targets.len(), plays.len());
        let out = (&mut self.commands, &mut self.effects, &mut self.sounds);
        t.dispatch(casting_id, &live, plays, &self.places, stage, out);
        let units: Vec<u32> = targets.iter().map(|t| t.unit).collect();
        let telegraphs = placed_by(&self.telegraphs, casting_id);
        t.launch(casting_id, &live, CastStage::Go, (&units, &telegraphs), stage, &mut self.missiles);
    }

    fn unit_changed(&mut self, unit: u32, units: &Units) {
        if units.get(unit).is_some_and(|u| u.dead) {
            self.finish_all_of(unit);
        }
    }

    fn finish_all_of(&mut self, caster: u32) {
        let of_unit = self.casts.iter().filter(|(_, c)| c.cast.caster == caster);
        for casting_id in of_unit.map(|(&id, _)| id).collect::<Vec<_>>() {
            self.finish(casting_id);
        }
    }

    fn finish(&mut self, casting_id: u32) {
        if self.casts.remove(&casting_id).is_some() {
            self.places.retain(|(cast, _), _| *cast != casting_id);
            self.telegraphs.retain(|(cast, ..), _| *cast != casting_id);
            self.commands.push(ActionCommand::Stop { cast: casting_id });
            self.sounds.push(CastSound::Stop { cast: casting_id });
            self.effects.push(EffectCommand::Stop { cast: casting_id });
            self.missiles.push(MissileCommand::End { cast: casting_id });
        }
    }

    /// `sequence` as a unit holding a weapon of class `weapon` plays it; as it is until the tables are read.
    pub fn by_weapon(&self, sequence: u16, weapon: u32) -> u16 {
        self.tables.as_ref().map_or(sequence, |t| t.remap.resolve(sequence, weapon))
    }

    /// Whether the tables have been read.
    pub fn has_tables(&self) -> bool {
        self.tables.is_some()
    }

    /// What the casts did with effect models since the last call.
    pub fn take_effects(&mut self) -> Vec<EffectCommand> {
        std::mem::take(&mut self.effects)
    }

    /// What the casts did with missiles since the last call.
    pub fn take_missiles(&mut self) -> Vec<MissileCommand> {
        std::mem::take(&mut self.missiles)
    }

    /// What to play this frame, with the bone priorities it needs; `None` until the tables are read.
    pub fn take(&mut self, stage: &dyn Stage, loading: bool) -> Option<(Vec<ActionCommand>, &BonePriorities)> {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(t) => (self.tables, self.pending) = (t, None),
                Err(mpsc::TryRecvError::Disconnected) => self.pending = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if !loading {
            self.run_demo(stage);
        }
        let commands = std::mem::take(&mut self.commands);
        Some((commands, &self.tables.as_ref()?.bones))
    }

    /// The sounds to play this frame, in order.
    pub fn take_sounds(&mut self) -> Vec<CastSound> {
        std::mem::take(&mut self.sounds)
    }

    /// What the demo cast just did, once.
    pub fn take_demo_step(&mut self) -> Option<DemoStep> {
        self.demo.step.take()
    }

    fn run_demo(&mut self, stage: &dyn Stage) {
        let Some((spell4_id, spell)) = self.tables.as_ref().and_then(|t| t.demo) else { return };
        let Some(player) = stage.player().filter(|_| self.demo.at <= Instant::now()) else { return };
        let wait = if self.demo.going {
            let hit = [HitTarget { unit: player, flags: 4, hit_kind: 0 }];
            self.go(DEMO_CAST, 0, if self.demo.misses { &[] } else { &hit }, stage);
            self.finish(DEMO_CAST);
            self.demo.step = Some(DemoStep::Go);
            DEMO_REST_MS
        } else {
            let cast = VisualCast { spell4_id, caster: player, target: player, executions: 0, local: true };
            let at = stage.place(player).unwrap_or_default();
            let place = Recorded { at: at.0, yaw: at.1, platform: 0 };
            self.start(DEMO_CAST, cast, spell, (at, vec![(player, place)], TelegraphPlaces::new()), stage);
            self.demo.step = Some(DemoStep::Start(spell4_id, spell));
            spell.duration_ms()
        };
        self.demo.going = !self.demo.going;
        self.demo.at = Instant::now() + std::time::Duration::from_millis(wait.into());
    }
}

impl Tables {
    /// Send each of `plays`: a sequence to the units' animations, a model to the effects.
    fn dispatch(
        &self,
        casting_id: u32,
        live: &Live,
        plays: Vec<VisualPlay>,
        places: &Places,
        stage: &dyn Stage,
        (commands, effects, sounds): (&mut Vec<ActionCommand>, &mut Vec<EffectCommand>, &mut Vec<CastSound>),
    ) {
        for play in plays {
            match play {
                VisualPlay::Sequence(p) => commands.push(self.fit(casting_id, live, &p, stage)),
                VisualPlay::Sound(play) => {
                    let event = self.event_delay(live, play.event, stage);
                    let fitted = FittedSound { cast: casting_id, caster: live.cast.caster, play, event, seed: live.seed };
                    sounds.push(CastSound::Play(Box::new(fitted)));
                }
                VisualPlay::Model(play) => {
                    let event = self.event_delay(live, play.event, stage);
                    effects.push(EffectCommand::Play { cast: casting_id, play, event, seed: live.seed });
                }
                VisualPlay::World(WorldModelPlay { model: play, at }) => {
                    let recorded = places.get(&(casting_id, play.unit)).copied();
                    let Some(place) = world_place(live, &play, at, recorded, stage) else { continue };
                    let event = self.event_delay(live, play.event, stage);
                    effects.push(EffectCommand::Place { cast: casting_id, play, place, event, seed: live.seed });
                }
            }
        }
    }

    /// Launch the missiles the cast's spell launches at `when` (`FUN_140546060`, `FUN_1405458e0`), with the cast's
    /// target nodes `targets` and the telegraphs it placed.
    fn launch(
        &self,
        casting_id: u32,
        live: &Live,
        when: CastStage,
        (targets, telegraphs): (&[u32], &[TelegraphPlace]),
        stage: &dyn Stage,
        out: &mut Vec<MissileCommand>,
    ) {
        let spell4_id = live.cast.spell4_id;
        let rows = self.missiles.launches(spell4_id, when, live.phase);
        if rows.is_empty() {
            return;
        }
        let (caster, target) = (live.cast.caster, live.cast.target);
        let cast = LaunchCast { caster, target, targets, telegraphs, player: stage.player() };
        // Flag 0x400's point: that far along the unit's facing (`FUN_1405b44a0`; yaw 0 faces −z).
        let ahead = self.missiles.ahead(spell4_id);
        let along = |at: Vec3, yaw| along_ground(stage.ground_normal(at), yaw);
        let anchor = |row: &MissileRow, from: End, end: End| match end {
            End::Unit(u) => Some(Anchor::Unit(u)),
            End::Ahead(u) => stage.place(u).zip(ahead).map(|((at, yaw), ahead)| {
                let forward = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
                Anchor::Along(at + forward * ahead, along(at, yaw))
            }),
            End::Telegraph(i) => {
                let point = Vec3::from_array(telegraphs.get(i)?.at);
                // With flag 0x400 as far as the telegraph, but along the origin unit's ground (`FUN_140621c30`).
                let origin = match from {
                    End::Unit(u) if row.flags & missile::flags::AHEAD != 0 => stage.place(u),
                    _ => None,
                };
                Some(origin.map_or(Anchor::Point(point), |(at, yaw)| Anchor::Along(point, along(at, yaw))))
            }
        };
        for row in rows {
            for route in missile::routes(&row, &cast, |u| stage.place(u).is_some()) {
                let (Some(from), Some(to)) = (anchor(&row, route.to, route.from), anchor(&row, route.from, route.to)) else { continue };
                let event = self.event_delay(live, row.event, stage);
                log::debug!("cast {casting_id}: missile {} from {from:?} to {to:?}", row.id);
                out.push(MissileCommand::Launch { cast: casting_id, row: row.clone(), from, to, event, seed: live.seed });
            }
        }
    }

    /// The caster's animation event `event` (0: none) that a play waits for.
    fn event_delay(&self, live: &Live, event: u32, stage: &dyn Stage) -> Option<EventDelay> {
        let caster = live.cast.caster;
        self.visuals.event_sequence(live.cast.spell4_id).filter(|_| event != 0).map(|id| EventDelay {
            unit: caster,
            event,
            sequences: sequence_chain(stage.fallbacks(), self.remap.resolve(id, stage.weapon_class(caster))),
        })
    }

    /// `play` as its unit plays it: the wound for the attacker's side, the weapon's sequences, and their fallbacks
    /// (`FUN_14071acb0`).
    fn fit(&self, casting_id: u32, live: &Live, play: &SequencePlay, stage: &dyn Stage) -> ActionCommand {
        let weapon = stage.weapon_class(play.unit);
        let sequences = play.sequences.map(|id| {
            let id = if play.remap { self.remap.resolve(wound_for(id, play.unit, live.cast.caster, stage), weapon) } else { id };
            if id == 0 { Vec::new() } else { sequence_chain(stage.fallbacks(), id) }
        });
        let event = self.event_delay(live, play.event, stage);
        let flags = sequences.iter().flatten().filter_map(|id| Some((*id, *self.flags.get(id)?))).collect();
        ActionCommand::Play(ActionPlay {
            unit: play.unit,
            cast: casting_id,
            sequences,
            delay_ms: play.delay_ms as f32,
            event,
            duration_ms: play.duration_ms.map(|d| d as f32),
            fit_ms: play.fit_cast.then_some(live.spell.duration_ms() as f32),
            own_channel: play.own_channel,
            force: play.own_channel && Some(play.unit) != stage.player(),
            priority: play.priority,
            seed: live.seed,
            flags,
        })
    }
}

/// Where a world model is put, as the cast has it when it plays (`FUN_140543630`, case 6): at the cast's position, or at
/// the one it recorded for the unit (`recorded`; `None` without one), turned to the other unit or else to the cast's
/// target when its row says so. For a model at its unit's point this is what stands in for the point.
///
/// **PROVISIONAL**: the yaws, the client's angle being lost in the decompiled code (spec §6.1).
fn world_place(
    live: &Live,
    play: &ModelPlay,
    at: WorldAt,
    recorded: Option<Recorded>,
    stage: &dyn Stage,
) -> Option<WorldPlace> {
    let here = Recorded { at: live.at, yaw: live.yaw, platform: 0 };
    let p = match at {
        WorldAt::Point | WorldAt::Cast => here,
        WorldAt::CastAsUnit => Recorded { yaw: stage.place(play.unit).map_or(live.yaw, |(_, yaw)| yaw), ..here },
        WorldAt::Recorded => recorded?,
    };
    let toward = if play.aim { play.other } else if play.face_target { play.target } else { 0 };
    let turned = stage.place(toward).filter(|_| toward != 0).and_then(|(to, _)| facing(p.at, to));
    let frame = turned.unwrap_or_else(|| Mat4::from_translation(p.at) * Mat4::from_rotation_y(p.yaw));
    Some(WorldPlace { anchored: at == WorldAt::Point, frame, platform: p.platform })
}

/// The direction a flag-0x400 missile flies in from a unit facing `yaw` on ground with `normal` (`FUN_14061a840`,
/// missile `+0x1e0`): the normal crossed with the unit's right, so forward along the slope it stands on. Level
/// ground gives the facing itself.
fn along_ground(normal: Vec3, yaw: f32) -> Vec3 {
    let forward = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
    let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
    normal.cross(right).normalize_or(forward)
}

/// The directional wound `unit` takes from `attacker`; any other sequence as it is.
fn wound_for(sequence: u16, unit: u32, attacker: u32, stage: &dyn Stage) -> u16 {
    if !matches!(sequence, spell_visual::SEQ_WOUND_L2R | spell_visual::SEQ_WOUND_R2L) {
        return sequence;
    }
    let (Some((at, yaw)), Some((from, _))) = (stage.place(unit), stage.place(attacker)) else { return sequence };
    let to = (from - at).normalize_or_zero();
    let (sy, cy) = yaw.sin_cos();
    // Yaw 0 faces −z, with +x to the right.
    spell_visual::wound(sequence, to.dot(Vec3::new(cy, 0.0, -sy)), to.dot(Vec3::new(-sy, 0.0, -cy)))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Two {
        attacker: Vec3,
        fallbacks: HashMap<u16, u16>,
    }

    #[test]
    fn a_direction_missile_follows_the_slope() {
        // Level ground: the facing (yaw 0 faces -z).
        assert!((along_ground(Vec3::Y, 0.0) - Vec3::NEG_Z).length() < 1e-6);
        assert!((along_ground(Vec3::Y, std::f32::consts::FRAC_PI_2) - Vec3::NEG_X).length() < 1e-6);
        // Ground rising 1 in 1 toward -z: the missile climbs at 45 degrees.
        let up = along_ground(Vec3::new(0.0, 1.0, 1.0).normalize(), 0.0);
        assert!((up - Vec3::new(0.0, 1.0, -1.0).normalize()).length() < 1e-6);
        // The same slope faced sideways: no climb.
        let side = along_ground(Vec3::new(0.0, 1.0, 1.0).normalize(), std::f32::consts::FRAC_PI_2);
        assert!((side - Vec3::NEG_X).length() < 1e-6);
    }

    impl Stage for Two {
        fn weapon_class(&self, _: u32) -> u32 {
            0
        }
        fn place(&self, unit: u32) -> Option<(Vec3, f32)> {
            match unit {
                1 => Some((Vec3::ZERO, 0.0)),
                2 => Some((self.attacker, 0.0)),
                _ => None,
            }
        }
        fn player(&self) -> Option<u32> {
            Some(1)
        }
        fn fallbacks(&self) -> &HashMap<u16, u16> {
            &self.fallbacks
        }
    }

    #[test]
    fn wounds_turn_to_the_attacker() {
        // Unit 1 faces −z.
        let from = |x: f32, z: f32| {
            let stage = Two { attacker: Vec3::new(x, 0.0, z), fallbacks: HashMap::new() };
            wound_for(1472, 1, 2, &stage)
        };
        assert_eq!([from(0.0, -3.0), from(0.0, 3.0), from(-3.0, 0.0), from(3.0, 0.0)], [1472, 1473, 1474, 1475]);
        let stage = Two { attacker: Vec3::ZERO, fallbacks: HashMap::new() };
        assert_eq!(wound_for(1472, 1, 9, &stage), 1472);
        assert_eq!(wound_for(110, 1, 2, &stage), 110);
    }

    /// Both a creature and the player's own unit: a stun by two casts, whose effects land before and after their
    /// messages, then each cause's end.
    #[test]
    fn a_state_plays_until_its_cause_is_gone() {
        use openstar_lua::openstar_rules::Formulas;
        use openstar_lua::UnitState;
        use openstar_protocol::wire::{
            SpellEffectInfo, SpellGo, SpellStart, SpellTargetInfo, UnitCCStateRemove, UnitCCStateSet, UnitDestroy,
        };
        for unit in [1, 2] {
            let units = Units::new(Formulas::default());
            units.insert(unit, UnitState::default());
            units.set_player(Some(1));
            let stage = Two { attacker: Vec3::ZERO, fallbacks: HashMap::new() };
            let mut casts = CastAnimations::without_tables();
            casts.tables = Some(Tables::default());
            let mut take = |m: AnyMessage| {
                units.apply(&m);
                casts.on_message(&m, &units, &stage);
                let ended = |c: &EffectCommand| matches!(c, EffectCommand::End { .. });
                let ends: Vec<_> = casts.take_effects().into_iter().filter(ended).collect();
                (casts.cc.iter().map(|p| (p.instance_id, p.key)).collect::<Vec<_>>(), ends)
            };
            let start = |casting_id| {
                AnyMessage::SpellStart(SpellStart { casting_id, caster_unit_id: 3, target_unit_id: unit, ..Default::default() })
            };
            let go = |casting_id, effect_instance_id| {
                let effects = vec![SpellEffectInfo { effect_instance_id, ..Default::default() }];
                let targets = vec![SpellTargetInfo { unit_id: unit, effects, ..Default::default() }];
                AnyMessage::SpellGo(SpellGo { casting_id, targets, ..Default::default() })
            };
            let set = |effect_instance_id| {
                AnyMessage::UnitCCStateSet(UnitCCStateSet { unit_id: unit, cc_state: 0, effect_instance_id })
            };
            let (first, second) = ((70, FIRST_CC_KEY), (71, FIRST_CC_KEY - 1));
            take(start(5));
            assert_eq!(take(go(5, 70)), (vec![], vec![]));
            assert_eq!(take(set(70)), (vec![first], vec![]));
            // The message first: nothing until the effect lands.
            assert_eq!(take(set(71)), (vec![first], vec![]));
            take(start(6));
            assert_eq!(take(go(6, 71)), (vec![first, second], vec![]));
            // One cause goes and the other plays on.
            let gone = UnitCCStateRemove { unit_id: unit, effect_instance_id: 70, ..Default::default() };
            let end = |(_, cast)| vec![EffectCommand::End { cast }];
            assert_eq!(take(AnyMessage::UnitCCStateRemove(gone)), (vec![second], end(first)));
            let gone = UnitDestroy { unit_id: unit, ..Default::default() };
            assert_eq!(take(AnyMessage::UnitDestroy(gone)), (vec![], end(second)));
        }
    }

    #[test]
    fn a_world_model_is_put_where_its_cast_says() {
        let t = Tables::default();
        // Unit 1 stands at the origin facing −z, unit 2 at (0, 0, 9).
        let stage = Two { attacker: Vec3::new(0.0, 0.0, 9.0), fallbacks: HashMap::new() };
        let quarter = std::f32::consts::FRAC_PI_2;
        let live = Live {
            cast: VisualCast { caster: 2, target: 1, ..Default::default() }, spell: SpellCast::default(), seed: 7,
            phase: 0, at: Vec3::new(4.0, 0.0, 9.0), yaw: quarter,
        };
        let recorded = Recorded { at: Vec3::new(1.0, 2.0, 3.0), yaw: 0.0, platform: 5 };
        let put = |at, aim, places: &Places| {
            let model = ModelPlay { aim, ..crate::spell_fx::tests::play(None) };
            let model = ModelPlay { unit: 1, other: 2, target: 1, ..model };
            let (mut commands, mut effects, mut sounds) = (Vec::new(), Vec::new(), Vec::new());
            let plays = vec![VisualPlay::World(WorldModelPlay { model, at })];
            t.dispatch(9, &live, plays, places, &stage, (&mut commands, &mut effects, &mut sounds));
            effects.pop().map(|e| if let EffectCommand::Place { place, .. } = e { place } else { panic!() })
        };
        let near = |p: &WorldPlace, at: Vec3, z: Vec3| {
            (p.frame.w_axis.truncate() - at).length() < 1e-5 && (p.frame.z_axis.truncate() - z).length() < 1e-5
        };
        let none = Places::new();
        // At the cast's position by its yaw, or as the unit stands.
        let cast = put(WorldAt::Cast, false, &none).unwrap();
        assert!(near(&cast, live.at, Vec3::X) && !cast.anchored);
        assert!(near(&put(WorldAt::CastAsUnit, false, &none).unwrap(), live.at, Vec3::Z));
        // Turned to the other unit.
        assert!(near(&put(WorldAt::Cast, true, &none).unwrap(), live.at, Vec3::NEG_X));
        assert!(put(WorldAt::Point, false, &none).unwrap().anchored);
        // Where the cast recorded the unit, or nowhere.
        assert_eq!(put(WorldAt::Recorded, false, &none), None);
        let kept = put(WorldAt::Recorded, false, &Places::from([((9, 1), recorded)])).unwrap();
        assert!(near(&kept, recorded.at, Vec3::Z) && kept.platform == 5);
    }

    #[test]
    fn a_play_is_fitted_to_its_unit() {
        let t = Tables::default();
        let stage = Two { attacker: Vec3::ZERO, fallbacks: HashMap::from([(110, 111), (111, 150)]) };
        let live = Live {
            cast: VisualCast { caster: 2, ..Default::default() }, spell: SpellCast::default(), seed: 7, phase: -1,
            at: Vec3::ZERO, yaw: 0.0,
        };
        let play = |unit| SequencePlay {
            unit, sequences: [110, 0, 0], delay_ms: 40, event: 0, duration_ms: Some(0), own_channel: true, priority: 3,
            remap: true, fit_cast: false,
        };
        let ActionCommand::Play(p) = t.fit(5, &live, &play(1), &stage) else { panic!() };
        assert_eq!((p.sequences, p.delay_ms, p.force, p.seed), ([vec![110, 111, 150], vec![], vec![]], 40.0, false, 7));
        // Another unit's own channel takes what it is given.
        let ActionCommand::Play(p) = t.fit(5, &live, &play(2), &stage) else { panic!() };
        assert!(p.force);
    }
}
