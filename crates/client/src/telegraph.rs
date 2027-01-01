//! The ground telegraphs of the casts in progress (`spec/rules/telegraphs.md`): 0x07FF SpellStart, 0x07FD SpellStartOwn
//! and 0x07F4 SpellGo say which spells are cast and where, [`openstar_rules::telegraph`] which telegraphs they draw and
//! how those look, and [`crate::scene`] draws them.
//!
//! - A cast's rows are looked at when its messages come and every frame (`FUN_140546e60`) and each appears once, at its
//!   time, where its flags anchor it: on a unit it then follows, where the cast started, or at one of the message's
//!   positions.
//! - A cast that ends as it should lets its timed telegraphs run on ([`Ending`]).
//! - Whose telegraph it is ([`Class`], `FUN_14054cf70`) gives its colour, and with the `spell.*TelegraphDisplay`
//!   settings whether it shows at all (`FUN_14054abc0`).
//!
//! `OPENSTAR_WORLD_CAST=<Spell4 id>` shows that spell's telegraphs with its animations ([`crate::cast_anim`]).
//!
//! **PROVISIONAL**: the size takes the hit radius from `Race.tbl`, not from a display that has its own.
//!
//! [`openstar_rules::telegraph`]: openstar_lua::openstar_rules::telegraph

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::time::Instant;

use glam::{Mat4, Vec3};
use openstar_lua::openstar_rules::telegraph::{
    flags, target, CastClock, Class, Life, Look, Looks, Stage as CastStage, TelegraphRow, BY_ROW, COLOUR_SETS,
    HELD_BY_CAST, SHOWN_BY_CLASS, SHOW_EXECUTING,
};
use openstar_lua::openstar_rules::{cast::method, Formulas, Telegraphs};
use openstar_lua::{CVar, ConsoleVariables, Units};
use openstar_protocol::wire::generated::structs::{SpellPositionA, SpellPositionB, Vector3};
use openstar_protocol::wire::AnyMessage;
use openstar_vfs::FileSystem;

use crate::cast_anim::{DemoStep, Stage, DEMO_CAST};
use crate::scene::{TelegraphDraw, TelegraphStyle};
use crate::units::table;

const SPELL4_TELEGRAPH: &str = "ClientData://DB/Spell4Telegraph.tbl";
const TELEGRAPH_DAMAGE: &str = "ClientData://DB/TelegraphDamage.tbl";
const GAME_FORMULA: &str = "ClientData://DB/GameFormula.tbl";

/// `Race.tbl` `hitRadius`, the same for every race.
pub const HIT_RADIUS: f32 = 1.2;
/// `Units::disposition`'s friendly, and the unit kinds that are players (a player and its ghost).
const FRIENDLY: u32 = 2;
pub(crate) const PLAYER_KINDS: [u32; 2] = [20, 23];

/// The telegraph settings of the Options screen's Combat page.
#[derive(Debug, Clone, PartialEq)]
pub struct TelegraphSettings {
    own: bool,
    ally: bool,
    enemy: bool,
    harmless: bool,
    wave: bool,
    ally_player: Detail,
    ally_npc: Detail,
    enemy_player: Detail,
    enemy_npc: Detail,
    /// Allied players' only from the player's group.
    party_only: bool,
    /// Enemy players' harmful ones only when they can hurt us.
    damaging_only: bool,
    pub style: TelegraphStyle,
}

/// `spell.<who>TelegraphDisplay` and its `Beneficial` and `Detrimental` halves.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Detail {
    shown: bool,
    beneficial: bool,
    detrimental: bool,
}

impl Detail {
    fn shows(self, beneficial: bool) -> bool {
        self.shown && if beneficial { self.beneficial } else { self.detrimental }
    }
}

impl TelegraphSettings {
    /// The variables a change of which is read again.
    pub fn affected_by(name: &str) -> bool {
        let name = name.to_ascii_lowercase();
        name.starts_with("spell.")
            && (name.contains("telegraph") || name.contains("fillopacity") || name.contains("outlineopacity"))
    }

    pub fn read(cvars: &ConsoleVariables) -> TelegraphSettings {
        let cvars = cvars.borrow();
        let on = |name: &str| !matches!(cvars.value(name), Some(CVar::Bool(false)));
        let number = |name: &str| match cvars.value(name) {
            Some(CVar::Number(n)) => *n,
            _ => 0.0,
        };
        let detail = |who: &str| Detail {
            shown: on(&format!("spell.{who}TelegraphDisplay")),
            beneficial: on(&format!("spell.{who}BeneficialTelegraphDisplay")),
            detrimental: on(&format!("spell.{who}DetrimentalTelegraphDisplay")),
        };
        // `FUN_140548db0`: the sets in the order of the Options screen's list, the last two the player's own.
        let set = (number("spell.telegraphColorSet") as usize).min(5);
        let custom = |n: u32| {
            let c = |who: &str| ["R", "G", "B"].map(|c| number(&format!("spell.custom{n}{who}TelegraphColor{c}")) as u8);
            let mut colours = COLOUR_SETS[0];
            for (class, who) in [
                (Class::Own, "Self"),
                (Class::Harmless, "EnemyHarmlessDetrimental"),
                (Class::EnemyPlayer, "EnemyPlayer"),
                (Class::EnemyNpc, "EnemyNPC"),
                (Class::Ally, "Ally"),
            ] {
                for beneficial in [false, true] {
                    let kind = match class {
                        Class::Own | Class::Harmless => "",
                        _ if beneficial => "Beneficial",
                        _ => "Detrimental",
                    };
                    let (channel, upper) = class.slot(beneficial);
                    colours[channel][usize::from(upper)] = c(&format!("{who}{kind}"));
                }
            }
            colours
        };
        let name = ["Default", "Deuteranopia", "Protanopia", "Tritanopia", "Custom1", "Custom2"][set];
        let opacity = |what: &str| {
            ["12", "34", "56", "78"].map(|c| (number(&format!("spell.{what}Opacity{name}_{c}")) / 100.0) as f32)
        };
        TelegraphSettings {
            own: on("spell.selfTelegraphDisplay"),
            ally: on("spell.allyTelegraphDisplay"),
            enemy: on("spell.enemyTelegraphDisplay"),
            harmless: on("spell.enemyHarmlessTelegraphDisplay"),
            wave: on("spell.waveTelegraphDisplay"),
            ally_player: detail("allyPlayer"),
            ally_npc: detail("allyNPC"),
            enemy_player: detail("enemyPlayer"),
            enemy_npc: detail("enemyNPC"),
            party_only: on("spell.partyMemberAllyTelegraphDisplay"),
            damaging_only: on("spell.enemyPlayerDetrimentalCanDmgOnlyTelegraphDisplay"),
            style: TelegraphStyle {
                colours: match set {
                    4 => custom(1),
                    5 => custom(2),
                    _ => COLOUR_SETS[set],
                },
                fill: opacity("fill"),
                outline: opacity("outline"),
            },
        }
    }

    /// `FUN_14054abc0`.
    fn shows(&self, caster: &Caster, beneficial: bool) -> bool {
        match caster.class {
            Class::Own => self.own,
            Class::Harmless => self.harmless,
            Class::Ally if caster.settled => self.ally,
            Class::EnemyPlayer | Class::EnemyNpc if caster.settled => self.enemy,
            Class::Ally if caster.player => {
                self.ally && self.ally_player.shows(beneficial) && (caster.grouped || !self.party_only)
            }
            Class::Ally => self.ally && self.ally_npc.shows(beneficial),
            Class::EnemyPlayer => {
                let hurts = beneficial || caster.flagged || !self.damaging_only;
                self.enemy && self.enemy_player.shows(beneficial) && hurts
            }
            Class::EnemyNpc => self.enemy && self.enemy_npc.shows(beneficial),
        }
    }
}

/// What a telegraph's caster is to the player, or is taken for.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Caster {
    class: Class,
    player: bool,
    /// In the player's group.
    grouped: bool,
    /// Both are PvP flagged.
    flagged: bool,
    /// It shows whenever its class does, whatever the variables say of whose and what kind it is (`FUN_14054abc0`).
    settled: bool,
}

impl Caster {
    /// `FUN_14054cf70`, and what `FUN_14054abc0` asks before the variables. `flags` are the spell's
    /// (`Spell4Base.telegraphFlagsEnum`). With no units (an offline world) every cast is the player's.
    fn of(caster: u32, beneficial: bool, flags: u32, player: Option<u32>, units: Option<&Units>) -> Caster {
        let mut c = Caster::by_unit(caster, beneficial, player, units);
        if flags & BY_ROW != 0 {
            // The danger of a mine is an enemy's, whoever's mine it is. The player's own then still shows.
            c.settled |= c.class == Class::Own;
            c.class = if beneficial { Class::Ally } else { Class::EnemyNpc };
        }
        c.settled |= flags & SHOWN_BY_CLASS != 0 && c.class != Class::Ally;
        c
    }

    fn by_unit(caster: u32, beneficial: bool, player: Option<u32>, units: Option<&Units>) -> Caster {
        let own = Caster { class: Class::Own, player: true, grouped: false, flagged: false, settled: false };
        let (Some(units), Some(player)) = (units, player) else { return own };
        if caster == player {
            return own;
        }
        let Some((kind, owner, group)) = units.get(caster).map(|u| (u.kind, u.owner, u.group_id)) else {
            return Caster { class: Class::EnemyNpc, player: false, ..own };
        };
        let is_player = PLAYER_KINDS.contains(&kind);
        if owner == player || units.driver(caster) == Some(player) {
            return Caster { player: is_player, ..own };
        }
        let flagged = units.is_pvp_flagged(player) && units.is_pvp_flagged(caster);
        let class = if units.disposition(player, caster) == FRIENDLY {
            Class::Ally
        } else if !is_player {
            Class::EnemyNpc
        } else if beneficial || flagged {
            Class::EnemyPlayer
        } else {
            Class::Harmless
        };
        let grouped = group != 0 && units.get(player).is_some_and(|p| p.group_id == group);
        Caster { class, player: is_player, grouped, flagged, settled: false }
    }
}

/// The tables behind the telegraphs.
struct Tables {
    telegraphs: Telegraphs,
    looks: Looks,
}

impl Tables {
    fn load(fs: &FileSystem) -> Option<Tables> {
        let started = Instant::now();
        let (by_spell, rows) = (table(fs, SPELL4_TELEGRAPH)?, table(fs, TELEGRAPH_DAMAGE)?);
        let telegraphs = Telegraphs::from_tbls(&by_spell, &rows).map_err(|e| log::warn!("telegraphs: {e}")).ok()?;
        let formulas = table(fs, GAME_FORMULA).and_then(|t| Formulas::from_tbl(&t).ok());
        log::info!("telegraphs: {} spells draw them, read in {:.1?}", telegraphs.len(), started.elapsed());
        Some(Tables { telegraphs, looks: formulas.map(|f| Looks::from_formulas(&f)).unwrap_or_default() })
    }
}

/// A position a message gives for one of its units.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Place {
    unit: u32,
    /// `targetTypeFlags` it stands for.
    flags: u32,
    at: Vec3,
    yaw: f32,
}

/// A cast in progress.
#[derive(Debug, Clone)]
struct Live {
    spell4_id: u32,
    caster: u32,
    target: u32,
    /// The units it hit.
    hit: Vec<u32>,
    /// Where it started.
    at: Vec3,
    yaw: f32,
    method: u32,
    flags: u32,
    duration_ms: u32,
    /// `Spell4.spellDuration`.
    spell_duration_ms: u32,
    started_ms: u32,
    /// The last SpellGo.
    went_ms: u32,
    stage: CastStage,
    phase: u8,
    /// 0x07FF `positions_a`, and `positions_b` by row and unit.
    places: Vec<Place>,
    row_places: HashMap<(u16, u32), (Vec3, f32)>,
    /// The rows that have appeared (`cast + 0x240`).
    spawned: HashSet<u32>,
}

impl Live {
    fn take_places(&mut self, a: &[SpellPositionA], b: &[SpellPositionB]) {
        for p in a {
            let place = Place { unit: p.unit_id, flags: p.flags.into(), at: vec3(&p.position), yaw: p.yaw };
            match self.places.iter_mut().find(|q| q.unit == place.unit) {
                Some(q) => *q = place,
                None => self.places.push(place),
            }
        }
        self.row_places.extend(b.iter().map(|p| ((p.key, p.unit_id), (vec3(&p.position), p.yaw))));
    }

    /// Where a row appears: the unit it stays with, if any, its position and yaw (`FUN_140546e60`).
    fn anchors(&self, row: &TelegraphRow, stage: &dyn Stage) -> Vec<(Option<u32>, Vec3, f32)> {
        let to = row.target_type;
        if row.has(flags::AT_POSITION_B) {
            let key = row.id as u16;
            let at = |unit| self.row_places.get(&(key, unit)).map(|&(at, yaw)| (None, at, yaw));
            return if to & target::CAST_POSITION != 0 {
                at(0).into_iter().collect()
            } else {
                self.places.iter().filter_map(|p| at(p.unit)).collect()
            };
        }
        if row.has(flags::AT_POSITION_A) {
            let wanted = if to == 0 { target::PRIMARY } else { to };
            return self.places.iter().filter(|p| p.flags & wanted != 0).map(|p| (None, p.at, p.yaw)).collect();
        }
        if to & target::CAST_POSITION != 0 {
            return vec![(None, self.at, self.yaw)];
        }
        let mut units = Vec::new();
        if to & target::CASTER != 0 {
            units.push(self.caster);
        }
        if to == 0 || to & target::PRIMARY != 0 {
            units.push(self.target);
        }
        if to & target::SECONDARY != 0 {
            units.extend(&self.hit);
        }
        units.into_iter().filter_map(|u| stage.place(u).map(|(at, yaw)| (Some(u), at, yaw))).collect()
    }
}

/// What becomes of a cast's telegraphs when it ends (`FUN_1405465f0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ending {
    /// It ran its course: the timed ones play on to their own end without it, unless their row says otherwise.
    LetGo,
    /// It was cut short: all of them fade out now.
    Cut,
}

impl Ending {
    /// With `Spell4CastResult` row `reason`; `all` is 0x07F9's `unknown_c`, at which none are let go.
    fn of(reason: u16, all: bool) -> Ending {
        if !all && matches!(reason, 0 | 7 | 8 | 0xb9) { Ending::LetGo } else { Ending::Cut }
    }
}

/// A telegraph on the ground.
#[derive(Debug, Clone)]
struct Shown {
    row: TelegraphRow,
    /// The cast it belongs to, `None` once that has let go of it ([`Ending`]).
    cast: Option<u32>,
    caster: u32,
    method: u32,
    /// `Spell4Base.telegraphFlagsEnum` (`tel + 0x8c`).
    flags: u32,
    /// The unit it stays with.
    unit: Option<u32>,
    at: Vec3,
    yaw: f32,
    life: Life,
}

impl Shown {
    /// The volumes to draw with `look` (`FUN_14054d170`, `FUN_14054ca10`).
    fn draws(&self, look: Look, class: Class, age_ms: u32) -> impl Iterator<Item = TelegraphDraw> {
        let row = self.row;
        let volumes = row.volumes(HIT_RADIUS, age_ms);
        let placed = Mat4::from_translation(self.at) * Mat4::from_rotation_y(self.yaw);
        // A position of `positions_b` already has the row's offset and rotation in it.
        let (frame, turned) = if row.has(flags::AT_POSITION_B) {
            (placed, row.rotation_degrees.to_radians())
        } else {
            let [x, y, z] = row.offset;
            (placed * Mat4::from_translation(Vec3::new(-x, y, -z)), 0.0)
        };
        let turn = move |yaw: f32| frame * Mat4::from_rotation_y(yaw - turned);
        let wave_world = turn(volumes.first().map_or(0.0, |v| v.yaw));
        let wave_span = volumes.last().map_or(([0.0; 2], [0.0; 2]), |v| row.wave_span(v, HIT_RADIUS, age_ms));
        let (channel, upper) = class.slot(row.beneficial());
        let (highlighted, reversed) = (row.highlighted(self.method), row.reversed(self.method));
        volumes.into_iter().map(move |volume| TelegraphDraw {
            world: turn(volume.yaw) * Mat4::from_translation(Vec3::from_array(volume.centre)),
            volume,
            wave_world,
            wave_span,
            look,
            channel,
            upper,
            highlighted,
            reversed,
            seconds: age_ms as f32 / 1000.0,
        })
    }
}

/// The place a ground-reticle spell is aimed at (`FUN_14053a210`, `spec/rules/ground-reticle.md`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reticle {
    pub spell4_id: u32,
    pub at: Vec3,
    /// The player's.
    pub yaw: f32,
    /// Whether the spell can be cast there.
    pub valid: bool,
}

impl Reticle {
    /// Its circle in the player's own colour, or in an enemy creature's where the spell cannot be cast (tel `+0x88` 1 and
    /// 2, `FUN_14054b1b0`).
    fn draws(&self, tables: &Tables, age_ms: u32) -> Vec<TelegraphDraw> {
        let class = if self.valid { Class::Own } else { Class::EnemyNpc };
        let rows = tables.telegraphs.reticle_of(self.spell4_id).iter();
        rows.flat_map(|&row| {
            // The enemy's harmful colour, whatever the row.
            let row = if self.valid { row } else { TelegraphRow { subtype: 0, ..row } };
            let shown = Shown {
                row,
                cast: None,
                caster: 0,
                method: 0,
                flags: 0,
                unit: None,
                at: self.at,
                yaw: self.yaw,
                life: Life::new(0, 0),
            };
            shown.draws(row.reticle_look(&tables.looks), class, age_ms).collect::<Vec<_>>()
        })
        .collect()
    }
}

/// The casts in progress and their telegraphs.
pub struct GroundTelegraphs {
    tables: Option<Tables>,
    pending: Option<Receiver<Option<Tables>>>,
    pub settings: TelegraphSettings,
    clock: Instant,
    casts: HashMap<u32, Live>,
    shown: Vec<Shown>,
    /// The ground reticle, and when it appeared.
    reticle: Option<(Reticle, u32)>,
}

impl GroundTelegraphs {
    /// Reads the tables on a background thread; there are no telegraphs before they arrive.
    pub fn new(fs: Arc<FileSystem>, settings: TelegraphSettings) -> GroundTelegraphs {
        let (tx, rx) = mpsc::channel();
        let spawned = std::thread::Builder::new().name("telegraphs".into()).spawn(move || {
            let _ = tx.send(Tables::load(&fs));
        });
        if let Err(e) = spawned {
            log::warn!("telegraphs: cannot read the tables: {e}");
        }
        GroundTelegraphs {
            tables: None,
            pending: Some(rx),
            settings,
            clock: Instant::now(),
            casts: HashMap::new(),
            shown: Vec::new(),
            reticle: None,
        }
    }

    fn now(&self) -> u32 {
        self.clock.elapsed().as_millis() as u32
    }

    /// Forget every cast (a world change).
    pub fn clear(&mut self) {
        self.casts.clear();
        self.shown.clear();
        self.reticle = None;
    }

    /// The ground reticle this frame, `None` for none.
    pub fn set_reticle(&mut self, reticle: Option<Reticle>) {
        let now = self.now();
        self.reticle = reticle.map(|r| {
            let since = self.reticle.filter(|(old, _)| old.spell4_id == r.spell4_id).map_or(now, |(_, since)| since);
            (r, since)
        });
    }

    /// Take a spell message, once `units` has applied it.
    pub fn on_message(&mut self, m: &AnyMessage, units: &Units, stage: &dyn Stage) {
        let now = self.now();
        match m {
            AnyMessage::SpellStart(s) => {
                self.server_start(s.casting_id, &s.positions_a, &s.positions_b, units, stage, now);
            }
            AnyMessage::SpellStartOwn(s) => {
                self.server_start(s.casting_id, &s.positions_a, &s.positions_b, units, stage, now);
            }
            AnyMessage::SpellGo(g) => {
                if let Some(live) = self.casts.get_mut(&g.casting_id) {
                    live.take_places(&g.positions_a, &g.positions_b);
                    live.hit = g.targets.iter().map(|t| t.unit_id).collect();
                }
                self.go(g.casting_id, g.phase, stage, now);
            }
            AnyMessage::SpellFinish(f) => self.finish(f.casting_id, Ending::LetGo, now),
            AnyMessage::SpellFinishWithReason(f) => {
                self.finish(f.casting_id, Ending::of(f.reason, f.unknown_c), now);
            }
            AnyMessage::SpellFailed(f) => self.finish(f.casting_id, Ending::of(f.reason, false), now),
            // Its last target gone, the cast is erased (`FUN_1405a5aa0`, `FUN_14053c8e0`).
            AnyMessage::SpellTargetsRemoved(r) if units.cast(r.casting_id).is_none() => {
                self.finish(r.casting_id, Ending::LetGo, now);
            }
            // `FUN_14045ec90` ends the casts of a unit that dies.
            AnyMessage::UnitHealth(h) if units.get(h.unit_id).is_some_and(|u| u.dead) => self.finish_of(h.unit_id, now),
            AnyMessage::UnitDeathState(d) if units.get(d.unit_id).is_some_and(|u| u.dead) => {
                self.finish_of(d.unit_id, now);
            }
            AnyMessage::UnitDestroy(d) => self.finish_of(d.unit_id, now),
            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn server_start(
        &mut self,
        id: u32,
        a: &[SpellPositionA],
        b: &[SpellPositionB],
        units: &Units,
        stage: &dyn Stage,
        now: u32,
    ) {
        let Some(cast) = units.cast(id) else { return };
        let mut live = Live {
            spell4_id: cast.spell4_id,
            caster: cast.caster,
            target: cast.target,
            hit: Vec::new(),
            at: Vec3::from_array(cast.position),
            yaw: cast.yaw,
            method: units.spells().get(cast.spell4_id).map_or(0, |s| s.cast_method),
            flags: units.spells().get(cast.spell4_id).map_or(0, |s| s.telegraph_flags),
            duration_ms: cast.duration_ms,
            spell_duration_ms: units.spells().get(cast.spell4_id).map_or(0, |s| s.spell_duration_ms),
            started_ms: now,
            went_ms: now,
            stage: CastStage::Casting,
            phase: 0,
            places: Vec::new(),
            row_places: HashMap::new(),
            spawned: HashSet::new(),
        };
        live.take_places(a, b);
        self.start(id, live, stage, now);
    }

    fn start(&mut self, id: u32, live: Live, stage: &dyn Stage, now: u32) {
        // A cast id used again: the old cast's telegraphs go (`FUN_140540c10`).
        self.finish(id, Ending::Cut, now);
        self.casts.insert(id, live);
        self.spawn(id, stage, now);
    }

    /// `FUN_14053e5a0` and `FUN_140546b70`: the telegraphs of the casting stage end, unless the spell is channeled.
    fn go(&mut self, id: u32, phase: u8, stage: &dyn Stage, now: u32) {
        let Some(live) = self.casts.get_mut(&id) else { return };
        (live.stage, live.phase, live.went_ms) = (CastStage::Executing, phase, now);
        // The rows due now appear with the message: an instant cast's end can come before the next frame.
        self.spawn(id, stage, now);
        let Some(live) = self.casts.get_mut(&id) else { return };
        if live.method == method::CHANNELED {
            return;
        }
        for t in self.shown.iter_mut().filter(|t| t.cast == Some(id)) {
            if t.row.display & SHOW_EXECUTING == 0 && t.row.end_ms == 0 {
                t.life.end(now);
                live.spawned.remove(&t.row.id);
            }
        }
    }

    /// `FUN_1405465f0`: each telegraph of the cast is let go of or fades out. **PROVISIONAL**: one the cast had marked
    /// (`tel + 0x80`) fades out as well in the client; what marks it is not followed.
    fn finish(&mut self, id: u32, ending: Ending, now: u32) {
        if self.casts.remove(&id).is_none() {
            return;
        }
        for t in self.shown.iter_mut().filter(|t| t.cast == Some(id)) {
            t.cast = None;
            if ending == Ending::Cut || t.row.end_ms == 0 || t.row.display & HELD_BY_CAST != 0 {
                t.life.end(now);
            }
        }
    }

    fn finish_of(&mut self, unit: u32, now: u32) {
        let of_unit: Vec<u32> = self.casts.iter().filter(|(_, c)| c.caster == unit).map(|(&id, _)| id).collect();
        of_unit.into_iter().for_each(|id| self.finish(id, Ending::Cut, now));
    }

    fn demo(&mut self, step: DemoStep, stage: &dyn Stage, now: u32) {
        let DemoStep::Start(spell4_id, spell) = step else { return self.go(DEMO_CAST, 0, stage, now) };
        let (Some(player), Some(t)) = (stage.player(), &self.tables) else { return };
        let Some((at, yaw)) = stage.place(player) else { return };
        // The server sends a place per row with its offset and rotation in it.
        let of_rows = t.telegraphs.of(spell4_id).iter().filter(|r| r.has(flags::AT_POSITION_B)).flat_map(|r| {
            let [x, y, z] = r.offset;
            let place = (at + Mat4::from_rotation_y(yaw).transform_vector3(Vec3::new(-x, y, -z)),
                yaw + r.rotation_degrees.to_radians());
            [0, player].map(|unit| ((r.id as u16, unit), place))
        });
        let live = Live {
            spell4_id,
            caster: player,
            target: player,
            hit: vec![player],
            at,
            yaw,
            method: spell.cast_method,
            flags: spell.telegraph_flags,
            duration_ms: spell.duration_ms(),
            spell_duration_ms: spell.spell_duration_ms,
            started_ms: now,
            went_ms: now,
            stage: CastStage::Casting,
            phase: 0,
            places: vec![Place { unit: player, flags: u32::MAX, at, yaw }],
            row_places: of_rows.collect(),
            spawned: HashSet::new(),
        };
        self.start(DEMO_CAST, live, stage, now);
    }

    /// This frame's telegraphs. `units` is `None` in an offline world, `demo` what its demo cast just did.
    pub fn tick(&mut self, units: Option<&Units>, stage: &dyn Stage, demo: Option<DemoStep>) -> Vec<TelegraphDraw> {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(t) => (self.tables, self.pending) = (t, None),
                Err(mpsc::TryRecvError::Disconnected) => self.pending = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        let now = self.now();
        if let Some(step) = demo {
            self.demo(step, stage, now);
        }
        self.advance(units, stage, now)
    }

    /// The rows of cast `id` that are due appear (`FUN_140546e60`).
    fn spawn(&mut self, id: u32, stage: &dyn Stage, now: u32) {
        let (Some(t), Some(live)) = (&self.tables, self.casts.get_mut(&id)) else { return };
        let (since_start, since_go) = (now.wrapping_sub(live.started_ms), now.wrapping_sub(live.went_ms));
        for row in t.telegraphs.of(live.spell4_id) {
            if live.spawned.contains(&row.id)
                || !row.shown(live.stage, Some(live.caster) == stage.player())
                || !row.due(live.stage, live.phase, since_start, since_go)
            {
                continue;
            }
            let from = if row.has(flags::PHASE_RELATIVE) { live.went_ms } else { live.started_ms };
            for (unit, at, yaw) in live.anchors(row, stage) {
                live.spawned.insert(row.id);
                log::debug!("cast {id}: telegraph {} (shape {}) at {at} yaw {yaw:.2}", row.id, row.shape);
                self.shown.push(Shown {
                    row: *row,
                    cast: Some(id),
                    caster: live.caster,
                    method: live.method,
                    flags: live.flags,
                    unit,
                    at,
                    yaw,
                    life: Life::new(from.wrapping_add(row.start_ms), now),
                });
            }
        }
    }

    fn advance(&mut self, units: Option<&Units>, stage: &dyn Stage, now: u32) -> Vec<TelegraphDraw> {
        let ids: Vec<u32> = self.casts.keys().copied().collect();
        ids.into_iter().for_each(|id| self.spawn(id, stage, now));
        let Some(t) = &self.tables else { return Vec::new() };
        let (casts, settings) = (&self.casts, &self.settings);
        let mut draws = Vec::new();
        self.shown.retain_mut(|s| {
            if let Some(unit) = s.unit {
                match stage.place(unit) {
                    Some((at, yaw)) => {
                        s.at = at;
                        if !s.row.has(flags::KEEP_YAW) {
                            s.yaw = yaw;
                        }
                    }
                    None => s.life.end(now),
                }
            }
            let clock = s.cast.and_then(|id| casts.get(&id)).map(|c| CastClock {
                started_ms: c.started_ms,
                duration_ms: c.duration_ms,
                spell_duration_ms: c.spell_duration_ms,
            });
            let caster = Caster::of(s.caster, s.row.beneficial(), s.flags, stage.player(), units);
            let quick = caster.player || caster.class == Class::Own;
            let Some(mut look) = s.life.step(now, &s.row, clock, s.method, quick, &t.looks) else { return false };
            if settings.shows(&caster, s.row.beneficial()) {
                if !settings.wave {
                    look.wave_strength = 0.0;
                }
                draws.extend(s.draws(look, caster.class, s.life.age_ms(now)));
            }
            true
        });
        if let Some((reticle, since)) = self.reticle.filter(|_| settings.own) {
            draws.extend(reticle.draws(t, now.wrapping_sub(since)));
        }
        draws
    }
}

fn vec3(v: &Vector3) -> Vec3 {
    Vec3::new(v.x, v.y, v.z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_lua::openstar_rules::SpellCast;

    struct One(Option<(Vec3, f32)>, HashMap<u16, u16>);

    impl Stage for One {
        fn weapon_class(&self, _: u32) -> u32 {
            0
        }
        fn place(&self, unit: u32) -> Option<(Vec3, f32)> {
            self.0.filter(|_| unit == 7)
        }
        fn player(&self) -> Option<u32> {
            Some(7)
        }
        fn fallbacks(&self) -> &HashMap<u16, u16> {
            &self.1
        }
    }

    fn with_rows(rows: Vec<TelegraphRow>) -> GroundTelegraphs {
        GroundTelegraphs {
            tables: Some(Tables { telegraphs: Telegraphs::from_rows([(1, rows)]), looks: Looks::default() }),
            pending: None,
            settings: TelegraphSettings::read(&openstar_lua::new_console_variables()),
            clock: Instant::now(),
            casts: HashMap::new(),
            shown: Vec::new(),
            reticle: None,
        }
    }

    fn row(id: u32, target_type: u32, flags: u32) -> TelegraphRow {
        let params = [5.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        TelegraphRow { id, params, target_type, flags, display: 4, ..Default::default() }
    }

    fn cast() -> DemoStep {
        DemoStep::Start(1, SpellCast { cast_time_ms: 1000, ..Default::default() })
    }

    #[test]
    fn a_telegraph_stays_with_its_unit_or_where_the_cast_began() {
        let mut g = with_rows(vec![row(1, target::CASTER, 0), row(2, target::CAST_POSITION, 0)]);
        let at = |x: f32| One(Some((Vec3::new(x, 0.0, 0.0), 0.0)), HashMap::new());
        g.demo(cast(), &at(1.0), 0);
        assert_eq!(g.advance(None, &at(1.0), 0).len(), 2);
        let draws = g.advance(None, &at(9.0), 100);
        let mut x: Vec<f32> = draws.iter().map(|d| d.world.w_axis.x).collect();
        x.sort_by(f32::total_cmp);
        assert_eq!(x, [1.0, 9.0]);
        // Neither shows while the spell executes: both fade, and are gone.
        g.go(DEMO_CAST, 0, &at(9.0), 1000);
        g.advance(None, &at(9.0), 1001);
        assert!((1002..1500).any(|t| g.advance(None, &at(9.0), t).is_empty()));
    }

    #[test]
    fn the_reticle_is_where_it_is_put_and_red_where_it_cannot_be() {
        let mut g = with_rows(vec![row(1, target::CASTER, 0), row(2, 0, flags::RETICLE)]);
        let stage = One(Some((Vec3::ZERO, 0.0)), HashMap::new());
        let at = |x: f32, valid| Reticle { spell4_id: 1, at: Vec3::new(x, 0.0, 0.0), yaw: 0.0, valid };
        g.set_reticle(Some(at(3.0, true)));
        let d = g.advance(None, &stage, 50);
        assert_eq!((d.len(), d[0].world.w_axis.x), (1, 3.0));
        assert_eq!((d[0].channel, d[0].upper), Class::Own.slot(false));
        assert_eq!(d[0].look.wave_strength, 0.0);
        g.set_reticle(Some(at(40.0, false)));
        let d = g.advance(None, &stage, 60);
        assert_eq!((d[0].channel, d[0].upper), Class::EnemyNpc.slot(false));
        // The cast itself does not show it.
        g.set_reticle(None);
        g.demo(cast(), &stage, 100);
        assert_eq!(g.advance(None, &stage, 100).len(), 1);
    }

    #[test]
    fn an_instant_casts_telegraph_outlives_it() {
        // *Dematerialize*'s row 2784: for the executing stage alone and 500 ms long; the cast is over within a frame.
        let timed = TelegraphRow { end_ms: 500, display: SHOW_EXECUTING, ..row(1, target::CASTER, 0) };
        let held = TelegraphRow { id: 2, display: SHOW_EXECUTING | HELD_BY_CAST, ..timed };
        let stage = One(Some((Vec3::ZERO, 0.0)), HashMap::new());
        let shown = |ending, until| {
            let mut g = with_rows(vec![timed, held]);
            g.demo(cast(), &stage, 0);
            g.go(DEMO_CAST, 0, &stage, 1);
            g.finish(DEMO_CAST, ending, 2);
            g.advance(None, &stage, until).into_iter().count()
        };
        // Let go of, it runs on; the one held by its cast fades, as both do when the cast is cut short.
        assert_eq!((shown(Ending::LetGo, 3), shown(Ending::Cut, 3)), (1, 0));
        assert_eq!(shown(Ending::LetGo, 400), 1);
        assert_eq!((Ending::of(8, false), Ending::of(8, true), Ending::of(11, false)),
            (Ending::LetGo, Ending::Cut, Ending::Cut));
    }

    #[test]
    fn a_row_with_its_own_place_takes_no_offset() {
        let placed = TelegraphRow { offset: [0.0, 0.0, 10.0], rotation_degrees: 90.0, ..row(3, 8, flags::AT_POSITION_B) };
        let free = TelegraphRow { flags: 0, id: 4, ..placed };
        let mut g = with_rows(vec![placed, free]);
        let stage = One(Some((Vec3::ZERO, 0.0)), HashMap::new());
        g.demo(cast(), &stage, 0);
        let d = g.advance(None, &stage, 0);
        // The demo's own place has the offset in it, so both land in the same spot.
        assert!(d[0].world.abs_diff_eq(d[1].world, 1e-5), "{:?} {:?}", d[0].world, d[1].world);
        assert!((d[0].world.w_axis.z + 10.0).abs() < 1e-5);
    }

    #[test]
    fn a_spell_can_say_whose_its_telegraphs_are() {
        let of = |flags, beneficial| Caster::of(7, beneficial, flags, Some(7), None);
        assert_eq!((of(0, false).class, of(0, false).settled), (Class::Own, false));
        // By its rows alone; the player's own among them always shows.
        assert_eq!((of(BY_ROW, false).class, of(BY_ROW, false).settled), (Class::EnemyNpc, true));
        assert_eq!(of(BY_ROW, true).class, Class::Ally);
        assert!(of(SHOWN_BY_CLASS, false).settled);
    }

    #[test]
    fn settings_pick_colours_and_who_shows() {
        let cvars = openstar_lua::new_console_variables();
        let s = TelegraphSettings::read(&cvars);
        assert_eq!((s.style.fill, s.style.outline), ([0.25, 0.85, 0.85, 0.85], [1.0, 1.0, 0.85, 0.85]));
        assert_eq!(s.style.colours, COLOUR_SETS[0]);
        let caster = |class| Caster { class, player: true, grouped: false, flagged: false, settled: false };
        assert!(s.shows(&caster(Class::Own), false));
        // Allied players' only from the group by default, and enemies' helpful ones not at all.
        assert!(!s.shows(&caster(Class::Ally), true));
        assert!(s.shows(&Caster { grouped: true, ..caster(Class::Ally) }, true));
        assert!(!s.shows(&caster(Class::EnemyPlayer), true));
        // Unless the spell has it show as its class does.
        assert!(s.shows(&Caster { settled: true, ..caster(Class::EnemyPlayer) }, true));
        {
            let mut c = cvars.borrow_mut();
            c.set("spell.telegraphColorSet", CVar::Number(4.0));
            c.set("spell.custom1EnemyNPCDetrimentalTelegraphColorR", CVar::Number(1.0));
            c.set("spell.selfTelegraphDisplay", CVar::Bool(false));
        }
        let s = TelegraphSettings::read(&cvars);
        // The player's own sets start as the default one.
        let mut colours = COLOUR_SETS[0];
        let (channel, upper) = Class::EnemyNpc.slot(false);
        colours[channel][usize::from(upper)][0] = 1;
        assert_eq!(s.style.colours, colours);
        assert!(!s.shows(&caster(Class::Own), false));
        assert!(TelegraphSettings::affected_by("spell.fillOpacityDefault_12"));
        assert!(!TelegraphSettings::affected_by("spell.holdToContinueCasting"));
    }
}
