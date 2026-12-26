//! A bank's objects: events, the actions they run, and the tree of sounds, containers and buses those play
//! (`FUN_1408413c0` dispatches on the type). `spec/rules/audio.md` has the layouts; every object of the client's banks
//! is read to its last byte.

use crate::{malformed, Result};

/// A little-endian reader that fails past the end.
pub struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Reader { data, at: 0 }
    }

    pub fn bytes(&mut self, n: usize) -> Option<&'a [u8]> {
        let b = self.data.get(self.at..self.at.checked_add(n)?)?;
        self.at += n;
        Some(b)
    }

    fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.bytes(N)?.try_into().ok()
    }

    pub fn u8(&mut self) -> Option<u8> {
        self.array().map(|[b]| b)
    }

    pub fn flag(&mut self) -> Option<bool> {
        self.u8().map(|b| b != 0)
    }

    pub fn u16(&mut self) -> Option<u16> {
        self.array().map(u16::from_le_bytes)
    }

    pub fn u32(&mut self) -> Option<u32> {
        self.array().map(u32::from_le_bytes)
    }

    pub fn f32(&mut self) -> Option<f32> {
        self.array().map(f32::from_le_bytes)
    }

    pub fn f64(&mut self) -> Option<f64> {
        self.array().map(f64::from_le_bytes)
    }

    pub fn remaining(&self) -> usize {
        self.data.len() - self.at
    }

    pub fn position(&self) -> usize {
        self.at
    }

    /// A `u32` count, then that many of `item`.
    fn list<T>(&mut self, mut item: impl FnMut(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        (0..self.u32()?).map(|_| item(self)).collect()
    }
}

/// The property IDs we use (the bundles of `FUN_1408502f0` / `FUN_140850240`).
pub mod property {
    /// Decibels.
    pub const VOLUME: u8 = 0;
    /// Cents.
    pub const PITCH: u8 = 2;
    /// How much the low-pass filter takes, 0 to 100.
    pub const LOW_PASS: u8 = 3;
    /// Decibels, on buses.
    pub const BUS_VOLUME: u8 = 4;
    /// Which to keep of those past a limit, 0 to 100.
    pub const PRIORITY: u8 = 5;
    /// Times to play, 0 for ever (an integer).
    pub const LOOP: u8 = 7;
    /// Where a sound played flat is between the sides, and between behind and in front, each -100 to 100.
    pub const PAN_SIDE: u8 = 11;
    pub const PAN_FRONT: u8 = 12;
    /// An action's delay in milliseconds (an integer).
    pub const DELAY: u8 = 14;
    /// An action's fade in milliseconds (an integer).
    pub const TRANSITION: u8 = 15;
    /// The first effect slot's switch: a curve gives 1 for off. The other three follow, then that of all four.
    pub const BYPASS_EFFECT: u8 = 24;
    /// Seconds before an object starts (`0x14084ed4b`). Only as a property, not in a curve.
    pub const INITIAL_DELAY: u8 = 25;
    /// Decibels more (`0x14084d7b3`).
    pub const MAKEUP: u8 = 33;
}

/// Property values by ID, each a float or an integer.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Properties(pub Vec<(u8, u32)>);

impl Properties {
    fn parse(r: &mut Reader) -> Option<Self> {
        let count = usize::from(r.u8()?);
        let ids = r.bytes(count)?;
        ids.iter().map(|id| Some((*id, r.u32()?))).collect::<Option<_>>().map(Properties)
    }

    pub fn int(&self, id: u8) -> Option<u32> {
        self.0.iter().find(|(i, _)| *i == id).map(|(_, v)| *v)
    }

    pub fn float(&self, id: u8) -> Option<f32> {
        self.int(id).map(f32::from_bits)
    }
}

/// The ranges a property is offset by at random, by ID.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Ranges(pub Vec<(u8, u32, u32)>);

impl Ranges {
    fn parse(r: &mut Reader) -> Option<Self> {
        let count = usize::from(r.u8()?);
        let ids = r.bytes(count)?;
        ids.iter().map(|id| Some((*id, r.u32()?, r.u32()?))).collect::<Option<_>>().map(Ranges)
    }

    pub fn float(&self, id: u8) -> Option<(f32, f32)> {
        self.0.iter().find(|r| r.0 == id).map(|r| (f32::from_bits(r.1), f32::from_bits(r.2)))
    }
}

/// A graph of points.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Curve {
    /// 0: the value as it is; 2: a gain, stored as the gain less one (`FUN_1408688f0` adds it back).
    pub scaling: u8,
    /// x, y, and the interpolation up to the next point.
    pub points: Vec<(f32, f32, u32)>,
}

impl Curve {
    fn points(r: &mut Reader, count: usize) -> Option<Vec<(f32, f32, u32)>> {
        (0..count).map(|_| Some((r.f32()?, r.f32()?, r.u32()?))).collect()
    }

    /// The curve's value at `x`, held past its ends (`FUN_140835ca0`). The scaling is left to the caller.
    pub fn at(&self, x: f32) -> f32 {
        let Some(last) = self.points.last() else { return 0.0 };
        match self.points.iter().position(|p| p.0 >= x) {
            None => last.1,
            Some(i) if i == 0 || self.points[i].0 == x => self.points[i].1,
            Some(i) => {
                let (a, b) = (self.points[i - 1], self.points[i]);
                a.1 + (b.1 - a.1) * shape(a.2, (x - a.0) / (b.0 - a.0))
            }
        }
    }

    /// The gain a curve of volume gives at `x`: scaled ones are a gain less one, others decibels.
    pub fn gain(&self, x: f32) -> f32 {
        let y = self.at(x);
        if self.scaling == 2 { (1.0 + y).max(0.0) } else { 10f32.powf(y / 20.0) }
    }
}

/// How far a segment of a curve has gone from its first point to the next, `t` of the way (`FUN_140837010`).
pub(crate) fn shape(interpolation: u32, t: f32) -> f32 {
    use std::f32::consts::{FRAC_PI_2, PI};
    match interpolation {
        0 => 1.0 - (1.0 - t).powi(3),
        1 => (t * FRAC_PI_2).sin(),
        2 => (3.0 - t) * t * 0.5,
        3 if t > 0.5 => 1.0 - 0.5 * (t * PI).sin(),
        3 => 0.5 * (t * PI).sin(),
        5 => 0.5 - 0.5 * (t * PI).cos(),
        6 => (t + 1.0) * t * 0.5,
        7 => 1.0 - (t * FRAC_PI_2).cos(),
        8 => t.powi(3),
        9 => 0.0,
        _ => t,
    }
}

/// A property driven by a game parameter (`FUN_140854560`).
#[derive(Debug, Clone, PartialEq)]
pub struct ParameterCurve {
    pub parameter: u32,
    /// A [`property`] ID.
    pub property: u32,
    pub curve: Curve,
}

fn parameter_curves(r: &mut Reader) -> Option<Vec<ParameterCurve>> {
    (0..r.u16()?)
        .map(|_| {
            let (parameter, property, _curve_id, scaling) = (r.u32()?, r.u32()?, r.u32()?, r.u8()?);
            let count = usize::from(r.u16()?);
            Some(ParameterCurve { parameter, property, curve: Curve { scaling, points: Curve::points(r, count)? } })
        })
        .collect()
}

/// What a state group changes on a node (`FUN_140853c70`).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct StateGroup {
    pub group: u32,
    /// Each state with its [`Object::State`]. One that is not listed changes nothing.
    pub states: Vec<(u32, u32)>,
}

fn state_groups(r: &mut Reader) -> Option<Vec<StateGroup>> {
    r.list(|r| {
        let (group, _sync) = (r.u32()?, r.u8()?);
        let states = (0..r.u16()?).map(|_| Some((r.u32()?, r.u32()?))).collect::<Option<_>>()?;
        Some(StateGroup { group, states })
    })
}

/// An effect in one of a node's or a bus's slots (`FUN_1408500f0`).
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct EffectSlot {
    pub index: u8,
    /// The effect object (type 18 or 19), 0 for none.
    pub effect: u32,
    /// Whether the effect was rendered into the media, and so is not run.
    pub rendered: bool,
    /// Switched off until a curve says otherwise ([`property::BYPASS_EFFECT`]).
    pub bypassed: bool,
}

/// An effect's settings (types 18 and 19): `u32` plug-in, `u32` size, that many bytes only the plug-in knows, and three
/// empty lists (but for one generator's).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct EffectSettings {
    pub plugin: u32,
    pub parameters: Vec<u8>,
}

/// The effects on a node or a bus (`FUN_1408500f0`): `u8` count; with any, `u8` bypass bits, then each `u8` slot,
/// `u32` effect, `u8` shared, `u8` rendered.
fn effects(r: &mut Reader) -> Option<Vec<EffectSlot>> {
    let count = r.u8()?;
    if count == 0 {
        return Some(Vec::new());
    }
    let bypassed = r.u8()?;
    (0..count)
        .map(|_| {
            let (index, effect, _shared, rendered) = (r.u8()?, r.u32()?, r.u8()?, r.flag()?);
            Some(EffectSlot { index, effect, rendered, bypassed: bypassed >> index.min(7) & 1 != 0 })
        })
        .collect()
}

/// A bus turned down while something plays through another (`FUN_14085c240`).
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Duck {
    pub bus: u32,
    pub decibels: f32,
    /// Milliseconds down, and up again.
    pub fade_out: u32,
    pub fade_in: u32,
    pub curve: u32,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Ducking {
    /// Milliseconds from the end of what played until the others come up again.
    pub recovery: u32,
    pub ducks: Vec<Duck>,
}

/// How a sound is placed (`FUN_140850410`).
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Positioning {
    /// Whether it is heard from where its game object is, and not just played.
    pub in_world: bool,
    /// Its [`Attenuation`], 0 for none.
    pub attenuation: u32,
    /// Whether it comes from its game object's direction.
    pub spatialise: bool,
    /// Played flat, whether it is put between the speakers ([`property::PAN_SIDE`], [`property::PAN_FRONT`]).
    pub pan: bool,
}

/// How a sound changes with its distance in metres (`FUN_14083d630`). The auxiliary sends' curves are not used yet, and
/// none of the client's has a cone.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Attenuation {
    pub volume: Option<Curve>,
    /// As [`property::LOW_PASS`].
    pub low_pass: Option<Curve>,
    /// How much of the circle around the listener it fills, in percent.
    pub spread: Option<Curve>,
}

impl Attenuation {
    fn parse(r: &mut Reader) -> Option<Attenuation> {
        if r.flag()? {
            r.bytes(16)?;
        }
        let uses = r.bytes(5)?;
        let curves = (0..r.u8()?)
            .map(|_| {
                let (scaling, count) = (r.u8()?, usize::from(r.u16()?));
                Some(Curve { scaling, points: Curve::points(r, count)? })
            })
            .collect::<Option<Vec<Curve>>>()?;
        parameter_curves(r)?;
        // 0xff, for none, is past them all.
        let curve = |n: usize| curves.get(usize::from(uses[n])).cloned();
        Some(Attenuation { volume: curve(0), low_pass: curve(3), spread: curve(4) })
    }
}

/// What every playable object has (`FUN_1408546e0`).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Node {
    /// The bus it plays through, 0 for its parent's.
    pub bus: u32,
    pub parent: u32,
    pub properties: Properties,
    pub ranges: Ranges,
    /// `None` for its parent's.
    pub positioning: Option<Positioning>,
    pub curves: Vec<ParameterCurve>,
    pub states: Vec<StateGroup>,
    /// Its own effects, and whether they replace its parent's.
    pub effects: Vec<EffectSlot>,
    pub replace_effects: bool,
    /// The auxiliary sends (`FUN_140850010`).
    pub aux: AuxSends,
    pub limit: VoiceLimit,
    /// Whether its priority counts and not its parent's.
    pub own_priority: bool,
    pub loudness: Loudness,
}

/// Whether the media below a node are brought to one loudness ([`crate::wem::Wem::loudness`]), and whether that is its own
/// setting or its parent's (the last but one, and the one before it, of the 13 bytes of `FUN_14084f950`; `0x14084d770`).
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Loudness {
    pub own: bool,
    pub normalised: bool,
}

/// How many may play below a node at once (`FUN_14084f950`).
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct VoiceLimit {
    /// `+0x58`: the most, 0 for any number.
    pub most: u16,
    /// `+0x5a` bit 4: counted over all game objects together, not for each.
    pub everywhere: bool,
    /// Past it the newest goes (`FUN_140854640`), not the oldest.
    pub drops_newest: bool,
    /// One past it goes silent and is not ended (`FUN_140854910`).
    pub keeps_silent: bool,
    /// The node's own limit counts besides its parent's (`FUN_140854630`).
    pub own: bool,
}

impl VoiceLimit {
    fn parse(r: &mut Reader) -> Option<VoiceLimit> {
        r.u8()?; // how a silent one comes back
        let (drops_newest, keeps_silent, most, everywhere) = (r.flag()?, r.flag()?, r.u16()?, r.flag()?);
        r.u8()?; // what one too quiet to be heard does
        let own = r.flag()?;
        // Whether the setting for quiet ones is its own, and of a dynamic range no bus uses.
        r.bytes(2)?;
        Some(VoiceLimit { most, everywhere, drops_newest, keeps_silent, own })
    }
}

/// Where a node sends to auxiliary buses (`FUN_140850010`): three flags, then `u8` has buses and, if set, four `u32`
/// buses (each 0 for none).
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct AuxSends {
    pub override_game: bool,
    pub use_game: bool,
    pub override_user: bool,
    pub user: [u32; 4],
}

impl Node {
    fn parse(r: &mut Reader) -> Option<Node> {
        let replace_effects = r.flag()?;
        let effects = effects(r)?;
        let (bus, parent) = (r.u32()?, r.u32()?);
        let own_priority = r.flag()?;
        r.u8()?; // whether the distance lowers it
        let properties = Properties::parse(r)?;
        let ranges = Ranges::parse(r)?;
        let mut positioning = None;
        if r.flag()? {
            let placed = positioning.insert(Positioning::default());
            let (two_d, three_d) = (r.flag()?, r.flag()?);
            if two_d {
                placed.pan = r.flag()?;
            }
            if three_d {
                let kind = r.u32()?;
                *placed = Positioning { in_world: kind & 3 == 1, attenuation: r.u32()?, spatialise: r.flag()?, pan: false };
                if kind & 3 == 1 {
                    r.u8()?;
                } else {
                    r.bytes(10)?;
                    let vertices = r.u32()? as usize;
                    r.bytes(vertices.checked_mul(16)?)?;
                    // Each path's range of vertices, then its random offsets.
                    let paths = r.u32()? as usize;
                    r.bytes(paths.checked_mul(16)?)?;
                }
            }
        }
        let mut aux = AuxSends { override_game: r.flag()?, use_game: r.flag()?, override_user: r.flag()?, user: [0; 4] };
        if r.flag()? {
            for bus in &mut aux.user {
                *bus = r.u32()?;
            }
        }
        let limit = VoiceLimit::parse(r)?;
        let loudness = Loudness { own: r.flag()?, normalised: r.flag()? };
        r.u8()?; // whether the media's envelope is used, by the dynamic range
        let states = state_groups(r)?;
        let curves = parameter_curves(r)?;
        Some(Node { bus, parent, properties, ranges, positioning, curves, states, effects, replace_effects, aux, limit, own_priority, loudness })
    }
}

/// A sound's media (`FUN_14083fd40`).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Source {
    pub plugin: u32,
    /// 0: in the bank `file`; 1: streamed; 2: streamed, with its start also in the bank.
    pub streaming: u32,
    pub id: u32,
    pub file: u32,
}

impl Source {
    fn parse(r: &mut Reader) -> Option<Source> {
        let source = Source { plugin: r.u32()?, streaming: r.u32()?, id: r.u32()?, file: r.u32()? };
        if source.streaming != 1 {
            r.bytes(8)?;
        }
        r.u8()?;
        if matches!(source.plugin & 0xf, 2 | 5) {
            let size = r.u32()? as usize;
            r.bytes(size)?;
        }
        Some(source)
    }

    /// Whether a file holds its samples, and not a plug-in that makes them.
    pub fn is_file(&self) -> bool {
        self.plugin & 0xf == 1
    }
}

/// A random or sequence container's settings (`FUN_14086dcf0`).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct RanSeq {
    /// Times a continuous container goes through its list, 0 for ever.
    pub loops: u16,
    /// Milliseconds.
    pub transition: f32,
    /// What the transition time is offset by at random.
    pub transition_range: (f32, f32),
    /// How many of the last picks not to pick again.
    pub avoid_repeat: u16,
    pub transition_mode: u8,
    pub shuffle: bool,
    pub sequence: bool,
    /// A continuous container plays its whole list, a step one a single entry each time.
    pub continuous: bool,
    /// The children to play and their weights.
    pub playlist: Vec<(u32, u32)>,
}

/// [`RanSeq::transition_mode`]: wait the transition time after each entry.
pub const TRANSITION_DELAY: u8 = 3;
/// [`RanSeq::transition_mode`]: start an entry each time the transition time is over.
pub const TRANSITION_RATE: u8 = 5;

/// A switch container (`FUN_14086b660`).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Switch {
    /// Whether the group is of states and not switches.
    pub state: bool,
    pub group: u32,
    pub default: u32,
    /// What each value plays.
    pub values: Vec<(u32, Vec<u32>)>,
}

/// One layer of a blend container: the parameter that fades its children, and each one's gain curve.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Layer {
    pub parameter: u32,
    pub children: Vec<(u32, Curve)>,
}

/// A stretch of a music track's media, in milliseconds (`FUN_1408947c0`).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Clip {
    pub sub_track: u32,
    pub source: u32,
    /// Where the untrimmed media would start.
    pub play_at: f64,
    /// Cut from the media's start, and (negative) from its end.
    pub begin_trim: f64,
    pub end_trim: f64,
    /// Of the whole media.
    pub duration: f64,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Track {
    pub sources: Vec<Source>,
    pub clips: Vec<Clip>,
}

/// A music segment, in milliseconds (`FUN_140892390`).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Segment {
    pub duration: f64,
    /// Marker ID and position. The first is the entry cue, the last the exit cue.
    pub markers: Vec<(u32, f64)>,
}

/// An entry of a music playlist (`FUN_140893020`), a segment or a group of the entries after it, depth first
/// (`FUN_140892a90`).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct PlaylistItem {
    pub segment: u32,
    pub children: u32,
    /// How a group goes through its children, 0 to 3; `u32::MAX` on a segment.
    pub kind: u32,
    /// Times to play, 0 for ever.
    pub loops: u16,
    pub weight: u32,
    pub avoid_repeat: u16,
    pub shuffle: bool,
}

/// A music switch container (`FUN_1408939d0`): the groups to look up, and the tree from their values to a child.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct MusicSwitch {
    /// Group, and whether it is of states.
    pub groups: Vec<(u32, bool)>,
    /// The tree's nodes: key (0 for any value), then a leaf's child or an inner node's first child index and count.
    pub tree: Vec<(u32, u32)>,
    /// How to go from one child to another. The first is for any two, the others for some.
    pub transitions: Vec<Transition>,
}

impl MusicSwitch {
    /// The transition from one child to another.
    ///
    /// **PROVISIONAL**: the last one that is for both, as the first is for any two. The client's search is not traced.
    pub fn transition(&self, from: u32, to: u32) -> Option<&Transition> {
        let has = |list: &[u32], id| list.iter().any(|i| *i == id || *i == ANY_OBJECT);
        self.transitions.iter().rev().find(|t| has(&t.from, from) && has(&t.to, to))
    }
}

/// In a [`Transition`], any object.
pub const ANY_OBJECT: u32 = u32::MAX;
/// [`Transition::sync`]: leave the playing segment at its exit cue.
pub const SYNC_EXIT_CUE: u32 = 7;

/// A rule for going from one piece of music to another (`FUN_140896160`). Its fades' offsets and curves, where it
/// enters the next piece, and the segment it may play in between are not used yet.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Transition {
    pub from: Vec<u32>,
    pub to: Vec<u32>,
    /// Milliseconds.
    pub fade_out: u32,
    pub fade_in: u32,
    /// When the playing piece is left: 0 at once, 7 at its exit cue.
    pub sync: u32,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Action {
    /// The action in the high byte, its scope in the low one.
    pub kind: u16,
    pub target: u32,
    pub properties: Properties,
    pub ranges: Ranges,
    /// The group and the value an action on a state or a switch sets.
    pub value: Option<(u32, u32)>,
    /// The objects an action on all others leaves alone.
    pub except: Vec<u32>,
    /// The value one on a game parameter sets, and the curve it goes there by.
    pub parameter: Option<(f32, u32)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Object {
    Sound(Node, Source),
    Action(Action),
    /// The actions it runs.
    Event(Vec<u32>),
    RanSeq(Node, RanSeq),
    Switch(Node, Switch),
    /// An actor-mixer: only the parent of others.
    Mixer(Node),
    Blend(Node, Vec<u32>, Vec<Layer>),
    /// A bus, whose `bus` is the one it plays into, and what it turns down while something plays through it.
    Bus(Node, Ducking),
    Effect(EffectSettings),
    Segment(Node, Vec<u32>, Segment),
    Track(Node, Track),
    MusicSwitch(Node, MusicSwitch),
    MusicPlaylist(Node, Vec<PlaylistItem>),
    Attenuation(Attenuation),
    /// What a state sets on the nodes that name it.
    State(Properties),
}

impl Object {
    /// The object in `body` (its ID first), `None` for a type we do not use.
    pub fn parse(kind: u8, body: &[u8]) -> Result<Option<Object>> {
        let r = &mut Reader::new(body);
        let object = match kind {
            1 => r.u32().and_then(|_| Properties::parse(r)).map(Object::State),
            2 => sound(r),
            3 => action(r),
            4 => r.u32().and_then(|_| r.list(Reader::u32)).map(Object::Event),
            5 => ran_seq(r),
            6 => switch(r),
            7 => mixer(r),
            8 => bus(r),
            9 => blend(r),
            10 => segment(r),
            11 => track(r),
            12 => music_switch(r),
            13 => music_playlist(r),
            14 => r.u32().and_then(|_| Attenuation::parse(r)).map(Object::Attenuation),
            18 | 19 => effect(r),
            _ => return Ok(None),
        };
        match object {
            Some(_) if r.remaining() > 0 => Err(malformed(format!("type {kind}: {} bytes left over", r.remaining()))),
            Some(object) => Ok(Some(object)),
            None => Err(malformed(format!("type {kind}: too short"))),
        }
    }

    /// What it has as a node of the tree.
    pub fn node(&self) -> Option<&Node> {
        match self {
            Object::Action(_) | Object::Event(_) | Object::Attenuation(_) | Object::State(_) | Object::Effect(_) => {
                None
            }
            Object::Sound(n, _)
            | Object::RanSeq(n, _)
            | Object::Switch(n, _)
            | Object::Mixer(n)
            | Object::Blend(n, ..)
            | Object::Bus(n, _)
            | Object::Segment(n, ..)
            | Object::Track(n, _)
            | Object::MusicSwitch(n, _)
            | Object::MusicPlaylist(n, _) => Some(n),
        }
    }
}

fn sound(r: &mut Reader) -> Option<Object> {
    r.u32()?;
    let source = Source::parse(r)?;
    Some(Object::Sound(Node::parse(r)?, source))
}

/// `FUN_140855e70`.
fn action(r: &mut Reader) -> Option<Object> {
    r.u32()?;
    let (kind, target) = (r.u16()?, r.u32()?);
    r.u8()?;
    let (properties, ranges) = (Properties::parse(r)?, Ranges::parse(r)?);
    let (mut value, mut except, mut parameter) = (None, Vec::new(), None);
    match kind >> 8 {
        0x12 | 0x19 => value = Some((r.u32()?, r.u32()?)),
        // A fade curve, then the exceptions.
        0x01..=0x03 => {
            r.u8()?;
            except = r.list(|r| Some((r.u32()?, r.u8()?).0))?;
        }
        // A fade curve, 1 for the value itself and not more or less than it is, the value, its random range, exceptions.
        0x13 => {
            let (curve, set) = (r.u8()?, r.u8()? == 1);
            let value = r.f32()?;
            parameter = set.then_some((value, curve.into()));
            r.bytes(r.remaining())?;
        }
        // A fade curve, then the sound's bank or a value, by kind: none used yet.
        _ => {
            r.bytes(r.remaining())?;
        }
    }
    Some(Object::Action(Action { kind, target, properties, ranges, value, except, parameter }))
}

fn mixer(r: &mut Reader) -> Option<Object> {
    r.u32()?;
    let node = Node::parse(r)?;
    r.list(Reader::u32)?;
    Some(Object::Mixer(node))
}

fn ran_seq(r: &mut Reader) -> Option<Object> {
    r.u32()?;
    let node = Node::parse(r)?;
    let loops = r.u16()?;
    r.bytes(4)?; // random offsets of the loop count
    let transition = r.f32()?;
    let transition_range = (r.f32()?, r.f32()?);
    let avoid_repeat = r.u16()?;
    let (transition_mode, random_mode, mode) = (r.u8()?, r.u8()?, r.u8()?);
    r.bytes(3)?; // weighted, reset at each play, restart backwards
    let continuous = r.flag()?;
    r.u8()?; // global
    r.list(Reader::u32)?;
    let playlist = (0..r.u16()?).map(|_| Some((r.u32()?, r.u32()?))).collect::<Option<_>>()?;
    let settings = RanSeq {
        loops,
        transition,
        transition_range,
        avoid_repeat,
        transition_mode,
        shuffle: random_mode == 1,
        sequence: mode == 1,
        continuous,
        playlist,
    };
    Some(Object::RanSeq(node, settings))
}

fn switch(r: &mut Reader) -> Option<Object> {
    r.u32()?;
    let node = Node::parse(r)?;
    let (kind, group, default) = (r.u32()?, r.u32()?, r.u32()?);
    r.u8()?; // whether a change of value is followed while playing
    r.list(Reader::u32)?;
    let values = r.list(|r| Some((r.u32()?, r.list(Reader::u32)?)))?;
    r.list(|r| r.bytes(18).map(|_| ()))?;
    Some(Object::Switch(node, Switch { state: kind == 1, group, default, values }))
}

/// `FUN_14086eb20`, `FUN_140865960`.
fn blend(r: &mut Reader) -> Option<Object> {
    r.u32()?;
    let node = Node::parse(r)?;
    let children = r.list(Reader::u32)?;
    let layers = r.list(|r| {
        r.u32()?;
        parameter_curves(r)?;
        let parameter = r.u32()?;
        let children = r.list(|r| {
            let child = r.u32()?;
            let count = r.u32()? as usize;
            Some((child, Curve { scaling: 0, points: Curve::points(r, count)? }))
        })?;
        Some(Layer { parameter, children })
    })?;
    Some(Object::Blend(node, children, layers))
}

/// `FUN_14085c240`.
fn bus(r: &mut Reader) -> Option<Object> {
    r.u32()?;
    let bus = r.u32()?;
    let properties = Properties::parse(r)?;
    // `0x14085c110`: what is above these is the same for all game objects, so the limit is too.
    r.bytes(2)?;
    let (drops_newest, keeps_silent, most, own) = (r.flag()?, r.flag()?, r.u16()?, r.flag()?);
    let limit = VoiceLimit { most, everywhere: true, drops_newest, keeps_silent, own };
    r.bytes(6)?; // the channels it has, and two switches of its dynamic range, which no bus uses
    let recovery = r.u32()?;
    r.f32()?; // the most it may be ducked by itself: -96 dB for all
    let ducks = r.list(|r| {
        let (bus, decibels, fade_out, fade_in, curve) = (r.u32()?, r.f32()?, r.u32()?, r.u32()?, r.u8()?);
        r.u8()?; // its volume or its bus volume, which come to the same
        Some(Duck { bus, decibels, fade_out, fade_in, curve: curve.into() })
    })?;
    let effects = effects(r)?;
    let curves = parameter_curves(r)?;
    let states = state_groups(r)?;
    let node = Node { bus, properties, curves, states, effects, limit, ..Node::default() };
    Some(Object::Bus(node, Ducking { recovery, ducks }))
}

fn effect(r: &mut Reader) -> Option<Object> {
    r.u32()?;
    let (plugin, size) = (r.u32()?, r.u32()? as usize);
    let parameters = r.bytes(size)?.to_vec();
    r.bytes(r.remaining())?;
    Some(Object::Effect(EffectSettings { plugin, parameters }))
}

fn track(r: &mut Reader) -> Option<Object> {
    r.u32()?;
    let sources = r.list(Source::parse)?;
    let clips = r.list(|r| {
        Some(Clip {
            sub_track: r.u32()?,
            source: r.u32()?,
            play_at: r.f64()?,
            begin_trim: r.f64()?,
            end_trim: r.f64()?,
            duration: r.f64()?,
        })
    })?;
    if !clips.is_empty() {
        r.u32()?;
    }
    // The clips' automation, not used yet.
    r.list(|r| {
        r.bytes(8)?;
        let points = r.u32()? as usize;
        r.bytes(points.checked_mul(12)?).map(|_| ())
    })?;
    let node = Node::parse(r)?;
    r.bytes(8)?; // the track's kind and how far it looks ahead
    Some(Object::Track(node, Track { sources, clips }))
}

/// `FUN_140891280`.
fn music_node(r: &mut Reader) -> Option<(Node, Vec<u32>)> {
    r.u32()?;
    let node = Node::parse(r)?;
    let children = r.list(Reader::u32)?;
    r.bytes(23)?; // the grid, tempo and time signature
    r.list(|r| r.bytes(24).map(|_| ()))?;
    Some((node, children))
}

fn segment(r: &mut Reader) -> Option<Object> {
    let (node, children) = music_node(r)?;
    let duration = r.f64()?;
    let markers = r.list(|r| {
        let marker = (r.u32()?, r.f64()?);
        let name = r.u32()? as usize;
        r.bytes(name)?;
        Some(marker)
    })?;
    Some(Object::Segment(node, children, Segment { duration, markers }))
}

/// `FUN_140896160`: the rules for going from one child to another.
fn transitions(r: &mut Reader) -> Option<Vec<Transition>> {
    r.list(|r| {
        let (from, to) = (r.list(Reader::u32)?, r.list(Reader::u32)?);
        let fade_out = r.u32()?;
        r.bytes(8)?; // its curve and offset
        let sync = r.u32()?;
        r.bytes(5)?; // a cue's ID, whether what follows the exit cue plays
        let fade_in = r.u32()?;
        r.bytes(20)?; // its curve and offset, where the next one starts
        if r.flag()? {
            r.bytes(30)?; // the segment in between
        }
        Some(Transition { from, to, fade_out, fade_in, sync })
    })
}

fn music_switch(r: &mut Reader) -> Option<Object> {
    let (node, _) = music_node(r)?;
    let transitions = transitions(r)?;
    r.u8()?;
    let depth = r.u32()? as usize;
    let groups = (0..depth).map(|_| r.u32()).collect::<Option<Vec<_>>>()?;
    let groups = groups.into_iter().map(|g| Some((g, r.u8()? == 1))).collect::<Option<_>>()?;
    let size = r.u32()? as usize;
    r.u8()?; // best match or weighted
    let tree = (0..size / 12)
        .map(|_| {
            let entry = (r.u32()?, r.u32()?);
            r.bytes(4)?; // weight and probability
            Some(entry)
        })
        .collect::<Option<_>>()?;
    Some(Object::MusicSwitch(node, MusicSwitch { groups, tree, transitions }))
}

fn music_playlist(r: &mut Reader) -> Option<Object> {
    let (node, _) = music_node(r)?;
    transitions(r)?; // between its segments, not used yet
    let items = r.list(|r| {
        let segment = r.u32()?;
        r.u32()?;
        let (children, kind, loops, weight) = (r.u32()?, r.u32()?, r.u16()?, r.u32()?);
        let (avoid_repeat, _weighted, shuffle) = (r.u16()?, r.u8()?, r.flag()?);
        Some(PlaylistItem { segment, children, kind, loops, weight, avoid_repeat, shuffle })
    })?;
    Some(Object::MusicPlaylist(node, items))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
    }

    #[test]
    fn reads_a_streamed_sound_with_a_curve() {
        // Structure_SFX.bnk, object 398938242.
        let body = hex(concat!(
            "8250c717010004000100000072bef10f72bef10f00000000000000f4f06f1f000001070000000000000000000000000032000002",
            "010100000000000000000100583c315b0300000078189c2d0002000000000000000000040000000000c8420000c84204000000",
        ));
        let Ok(Some(Object::Sound(node, source))) = Object::parse(2, &body) else { panic!() };
        assert_eq!(source, Source { plugin: 0x4_0001, streaming: 1, id: 0x0ff1_be72, file: 0x0ff1_be72 });
        assert_eq!((node.bus, node.parent), (0, 0x1f6f_f0f4));
        assert_eq!(node.properties.int(property::LOOP), Some(0));
        assert_eq!(node.curves.len(), 1);
        assert_eq!(node.curves[0].curve.at(25.0), 25.0);
        assert!(Object::parse(2, &body[..body.len() - 1]).is_err());
    }

    #[test]
    fn reads_a_bus_volume_curve() {
        // Init.bnk, the UI bus: gain 0 to 1 over its first parameter.
        let body = hex(concat!(
            "b70d775cea484acd041a1b1c1f000000000000c842000000000000c84200000000000000000000000001e80300009a99c0c20000",
            "00000002008e00e8bb04000000fdc8192802020000000000fffe7fbf040000000000803f0000000004000000de9a5c7e04000000",
            "833c8a2902030000000000fffe7fbf0400000077be7f3f000080bf040000000000803f000000000400000000000000",
        ));
        let Ok(Some(Object::Bus(node, ducking))) = Object::parse(8, &body) else { panic!() };
        assert_eq!((node.bus, node.limit.most, ducking.recovery, ducking.ducks.len()), (0xcd4a_48ea, 0, 1000, 0));
        let volume = &node.curves[0];
        assert_eq!((volume.parameter, volume.property, volume.curve.scaling), (3_152_543_886, 4, 2));
        assert!((1.0 + volume.curve.at(0.5) - 0.5).abs() < 1e-3);
    }

    #[test]
    fn reads_what_a_bus_ducks_and_its_limit() {
        // Init.bnk, 1276053785: the bus of the units' and the communicator's voices.
        let body = hex(concat!(
            "19090f4c33c0703d05041a1b1c1f00002041000000000000c842000000000000c84200000100010001000000000001e803000000",
            "00c0c2030000003e5d7017000000c100000000dc050000030078864f49000000c100000000dc0500000300d636f0ed000000c100",
            "000000dc0500000300000300bdef8da4030000008e57850200040000000000000082420400000012ab8141000028420400000000",
            "00a04100000000090000000000c8420000000004000000de9a5c7e04000000d8802e0a02030000000000000080bf090000007",
            "7be7f3f000080bf040000000000803f00000000040000007888223004000000e07b2d1b02020000000000fffe7fbf04000000000",
            "0803f000000000400000000000000",
        ));
        let Ok(Some(Object::Bus(node, ducking))) = Object::parse(8, &body) else { panic!() };
        assert_eq!((node.bus, node.properties.float(property::BUS_VOLUME)), (1_030_799_411, Some(10.0)));
        // One voice at a time, and the newest is the one that has to wait.
        let limit = VoiceLimit { most: 1, everywhere: true, drops_newest: true, keeps_silent: false, own: true };
        assert_eq!(node.limit, limit);
        let duck = |bus| Duck { bus, decibels: -8.0, fade_out: 0, fade_in: 1500, curve: 3 };
        assert_eq!(ducking.ducks, [393_239_870, 1_229_948_536, 3_991_942_870].map(duck));
        assert_eq!(ducking.recovery, 1000);
    }

    #[test]
    fn the_last_transition_for_both_applies() {
        let rule = |from, to, sync| Transition { from: vec![from], to: vec![to], sync, ..Transition::default() };
        let transitions = vec![rule(ANY_OBJECT, ANY_OBJECT, 7), rule(1, 2, 0), rule(ANY_OBJECT, 3, 2)];
        let switch = MusicSwitch { transitions, ..MusicSwitch::default() };
        let sync = |from, to| switch.transition(from, to).map(|t| t.sync);
        assert_eq!([sync(1, 2), sync(2, 1), sync(9, 3)], [Some(0), Some(7), Some(2)]);
        assert_eq!(MusicSwitch::default().transition(1, 2), None);
    }

    #[test]
    fn steps_hold_their_value() {
        let curve = Curve { scaling: 0, points: vec![(0.0, 1.0, 9), (10.0, 5.0, 4), (20.0, 7.0, 4)] };
        assert_eq!([-1.0, 9.0, 10.0, 15.0, 30.0].map(|x| curve.at(x)), [1.0, 1.0, 5.0, 6.0, 7.0]);
    }

    #[test]
    fn curves_bend_between_their_points() {
        // Every shape goes from the first point to the next, by its own way.
        let half = |kind| {
            let curve = Curve { scaling: 0, points: vec![(0.0, 0.0, kind), (2.0, 1.0, 4)] };
            assert!((curve.at(0.002) < 0.01 && curve.at(1.998) > 0.99) || kind == 9, "{kind}");
            (curve.at(1.0) * 1000.0).round()
        };
        assert_eq!([0, 1, 2, 3, 4, 5, 6, 7, 8].map(half), [875.0, 707.0, 625.0, 500.0, 500.0, 500.0, 375.0, 293.0, 125.0]);
    }

    #[test]
    fn reads_an_attenuation() {
        let curve = |points: &[(f32, f32)]| {
            let mut bytes = vec![2];
            bytes.extend((points.len() as u16).to_le_bytes());
            for (x, y) in points {
                bytes.extend([x.to_le_bytes(), y.to_le_bytes(), 4u32.to_le_bytes()].concat());
            }
            bytes
        };
        let mut body = vec![7, 0, 0, 0, 0, 0, 0xff, 0xff, 1, 0xff, 2];
        body.extend([curve(&[(0.0, 0.0), (40.0, -1.0)]), curve(&[(0.0, 10.0)]), vec![0, 0]].concat());
        let Ok(Some(Object::Attenuation(a))) = Object::parse(14, &body) else { panic!() };
        assert_eq!(a.volume.map(|c| c.gain(10.0)), Some(0.75));
        assert_eq!((a.low_pass.map(|c| c.at(3.0)), a.spread), (Some(10.0), None));
    }
}
