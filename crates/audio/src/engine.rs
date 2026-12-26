//! Posts events and mixes what they start into a stereo stream at [`RATE`].
//!
//! An event runs its actions. A play action walks down its target to the sounds to play; a sound's volume is the sum of
//! its own and that of every object above it, then of the buses it goes through, each moved by the game parameters.
//! Media is asked for ([`Engine::take_requests`]) and handed over ([`Engine::supply`]) by whoever runs the engine, so
//! nothing here waits on a file.
//!
//! Events are posted on game objects. Each can have a place ([`Place`]), which sets the volume, the filter and the side
//! of the sounds that are heard from where they are, and switches and parameters of its own.
//!
//! What goes through a bus with effects is mixed apart ([`crate::buses`]), and how many may play at once is
//! [`crate::limits`]'.
//!
//! Not done yet, each left out of the mix: the reverbs and two rare effects, crossfades between a container's entries, the
//! segments and the beats music changes over with, and sounds a plug-in makes.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::bank::{Bank, Follower, StateTimes};
use crate::buses::{Buses, Ducks};
use crate::codebooks::Codebooks;
use crate::decoder::Media;
use crate::effects::Effect;
use crate::hirc::{property, shape, Action, Curve, EffectSettings, MusicSwitch, Node, Object, Properties, RanSeq, Source};
use crate::hirc::{SYNC_EXIT_CUE, TRANSITION_DELAY, TRANSITION_RATE};
use crate::limits::Admissions;
use crate::music::{Cursor, Music, Playlist};
use crate::place::{Panning, Place};
use crate::voice::{Block, Stretch, Voice};

pub use crate::voice::MediaRef;

/// Frames per second of the mix.
pub const RATE: u32 = 48_000;

/// Frames mixed at a time: what volumes follow parameters by.
const BLOCK: usize = 512;

/// Deepest tree of containers, and longest chain of parents and buses, followed.
const MAX_DEPTH: usize = 64;

/// Most play actions playing at once. Only a guard: the client's own limits are the banks' ([`crate::limits`]).
const MAX_PLAYING: usize = 256;

/// Entries in a row with nothing to hear before a container's list is given up.
const MAX_EMPTY: u32 = 16;

/// How long media nothing plays is kept, and how often that is looked at.
const KEEP_MEDIA: u64 = 30 * RATE as u64;
const SWEEP_MEDIA: u64 = 5 * RATE as u64;

/// The shortest fade, in milliseconds, between pieces of music that change over at once: a cut would click.
const SHORTEST_FADE: u32 = 10;

/// Milliseconds as frames of the mix.
pub(crate) fn frames(ms: f64) -> usize {
    (ms.max(0.0) * f64::from(RATE) / 1000.0).round() as usize
}

impl MediaRef {
    pub(crate) fn of(source: &Source) -> MediaRef {
        MediaRef { bank: if source.streaming == 0 { source.file } else { 0 }, id: source.id }
    }
}

enum Slot {
    Requested,
    Here(Media, u64),
    Missing,
}

/// What picks a container's entries, remembering its last picks.
#[derive(Default)]
pub(crate) struct Picker {
    next: usize,
    recent: VecDeque<usize>,
    /// Those played since a shuffled list last started over.
    played: Vec<usize>,
}

impl Picker {
    /// The next entry: the one after the last in a sequence, or one at random by weight that was not among the last
    /// `avoid` picks, nor (shuffled) played yet this time round.
    pub fn pick(
        &mut self,
        weights: &[u32],
        sequence: bool,
        shuffle: bool,
        avoid: usize,
        world: &mut World,
    ) -> Option<usize> {
        if weights.is_empty() {
            return None;
        }
        if sequence {
            let pick = self.next % weights.len();
            self.next = pick + 1;
            return Some(pick);
        }
        if self.played.len() >= weights.len() {
            self.played.clear();
        }
        self.recent.truncate(avoid.min(weights.len() - 1));
        let allowed = |i: &usize| !self.recent.contains(i) && !(shuffle && self.played.contains(i));
        let mut choices: Vec<usize> = (0..weights.len()).filter(allowed).collect();
        if choices.is_empty() {
            choices = (0..weights.len()).filter(|i| !self.played.contains(i)).collect();
        }
        let total: u64 = choices.iter().map(|i| u64::from(weights[*i])).sum();
        let mut at = world.random(0.0, 1.0) as f64 * total as f64;
        let pick = *choices.iter().find(|i| {
            at -= f64::from(weights[**i]);
            at < 0.0
        }).or(choices.last())?;
        self.recent.push_front(pick);
        if shuffle {
            self.played.push(pick);
        }
        Some(pick)
    }
}

/// What is set on one game object alone.
#[derive(Default)]
struct GameObject {
    place: Option<Place>,
    switches: HashMap<u32, u32>,
    parameters: HashMap<u32, f32>,
    /// Told to be forgotten: it goes once nothing plays on it.
    gone: bool,
}

/// How a sound is mixed at the moment.
pub(crate) struct Mix {
    pub gain: f32,
    pub cents: f32,
    /// 0 to 100, as [`property::LOW_PASS`].
    pub low_pass: f32,
    pub panning: Panning,
    /// The first bus with effects on the way out, whose gain and that of those after it are not in [`Mix::gain`].
    pub bus: Option<u32>,
}

/// The state of a group no state was set in: the hash of `None`, which the banks name it by.
const NO_STATE: u32 = 748_895_195;

/// The state a group is in, and how far it has come from what it was in before.
#[derive(Debug, Clone, Default)]
struct StateChange {
    state: u32,
    /// How much of what each state sets applied when the state was set.
    before: Vec<(u32, f32)>,
    since: u64,
    /// Frames the change takes.
    time: u64,
}

impl StateChange {
    /// How much of what a state sets applies at a time.
    fn share(&self, state: u32, now: u64) -> f32 {
        let done = if self.time == 0 { 1.0 } else { ((now - self.since) as f32 / self.time as f32).min(1.0) };
        let before = self.before.iter().find(|b| b.0 == state).map_or(0.0, |b| b.1);
        let after = if state == self.state { 1.0 } else { 0.0 };
        before + (after - before) * done
    }
}

/// A game parameter on its way to a value (action 0x13).
struct Ramp {
    from: f32,
    to: f32,
    since: u64,
    time: u64,
    curve: u32,
}

/// All that what is playing reads: the objects, the game's parameters and states, and the media.
pub(crate) struct World {
    objects: HashMap<u32, Object>,
    /// The gain curves blend containers give their children: the parameter and the curve, by child.
    blends: HashMap<u32, Vec<(u32, Curve)>>,
    parameters: HashMap<u32, f32>,
    ramps: HashMap<u32, Ramp>,
    states: HashMap<u32, StateChange>,
    state_times: HashMap<u32, StateTimes>,
    /// The switch groups that follow a parameter.
    followers: HashMap<u32, Follower>,
    game_objects: HashMap<u64, GameObject>,
    /// The game object of what is being started or mixed.
    current: u64,
    muted: HashSet<u32>,
    /// The buses with effects we have.
    effect_buses: HashSet<u32>,
    pub ducks: Ducks,
    pub admissions: Admissions,
    /// What containers that play one entry each time picked last.
    pickers: HashMap<u32, Picker>,
    pub codebooks: Option<Arc<Codebooks>>,
    media: HashMap<MediaRef, Slot>,
    requests: Vec<MediaRef>,
    random: u64,
    /// Frames mixed since the start.
    now: u64,
}

impl World {
    pub fn new(seed: u64) -> World {
        World {
            objects: HashMap::new(),
            blends: HashMap::new(),
            parameters: HashMap::new(),
            ramps: HashMap::new(),
            states: HashMap::new(),
            state_times: HashMap::new(),
            followers: HashMap::new(),
            game_objects: HashMap::new(),
            current: 0,
            muted: HashSet::new(),
            effect_buses: HashSet::new(),
            ducks: Ducks::default(),
            admissions: Admissions::default(),
            pickers: HashMap::new(),
            codebooks: None,
            media: HashMap::new(),
            requests: Vec::new(),
            random: seed | 1,
            now: 0,
        }
    }

    pub fn object(&self, id: u32) -> Option<&Object> {
        self.objects.get(&id)
    }

    /// The media if it is here, `Some(None)` if there is none, `None` while it is being read.
    pub fn media(&mut self, media: MediaRef) -> Option<Option<Media>> {
        match self.media.get_mut(&media) {
            Some(Slot::Here(bytes, used)) => {
                *used = self.now;
                Some(Some(bytes.clone()))
            }
            Some(Slot::Missing) => Some(None),
            Some(Slot::Requested) => None,
            None => {
                self.media.insert(media, Slot::Requested);
                self.requests.push(media);
                None
            }
        }
    }

    /// A number from `low` up to `high` (xorshift).
    fn random(&mut self, low: f32, high: f32) -> f32 {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 7;
        self.random ^= self.random << 17;
        low + (high - low) * ((self.random >> 40) as f32 / (1u64 << 24) as f32)
    }

    /// An object and those above it, and then the buses from the first one named: whether each is a bus.
    fn chain(&self, id: u32) -> impl Iterator<Item = (u32, &Node)> {
        let (mut at, mut bus, mut in_buses) = (id, 0, false);
        std::iter::from_fn(move || {
            if at == 0 && !in_buses {
                in_buses = true;
                at = bus;
            }
            let (id, node) = (at, self.objects.get(&at)?.node()?);
            if in_buses {
                at = node.bus;
            } else {
                bus = if bus == 0 { node.bus } else { bus };
                at = node.parent;
            }
            Some((id, node))
        })
        .take(MAX_DEPTH)
    }

    /// An object and those above it.
    pub fn objects_above(&self, id: u32) -> impl Iterator<Item = (u32, &Node)> {
        self.chain(id).take_while(|(id, _)| !self.is_bus(*id))
    }

    /// The buses an object plays through, from the first one named.
    pub fn buses_above(&self, id: u32) -> impl Iterator<Item = (u32, &Node)> {
        self.chain(id).skip_while(|(id, _)| !self.is_bus(*id))
    }

    /// A bus and those it plays into.
    pub fn buses_from(&self, bus: u32) -> impl Iterator<Item = (u32, &Node)> {
        self.chain(bus)
    }

    fn is_bus(&self, id: u32) -> bool {
        matches!(self.objects.get(&id), Some(Object::Bus(..)))
    }

    /// The game object of what is being started or mixed.
    pub fn current(&self) -> u64 {
        self.current
    }

    pub fn effect_buses(&self) -> &HashSet<u32> {
        &self.effect_buses
    }

    pub fn effects_of_bus(&self, bus: u32) -> impl Iterator<Item = &EffectSettings> {
        let slots = self.objects.get(&bus).and_then(Object::node).map_or(&[][..], |node| &node.effects);
        slots.iter().filter(|slot| !slot.rendered && !slot.bypassed).filter_map(|slot| self.effect(slot.effect))
    }

    fn effect(&self, id: u32) -> Option<&EffectSettings> {
        match self.objects.get(&id)? {
            Object::Effect(settings) => Some(settings),
            _ => None,
        }
    }

    /// The effects on a sound, each with the node that has it and its slot: those of the nearest object whose own
    /// replace its parent's, else of the topmost.
    pub fn inserts(&self, id: u32) -> impl Iterator<Item = (u32, u8, &EffectSettings)> {
        let mut nodes = self.objects_above(id).peekable();
        let mut found = None;
        while let Some((id, node)) = nodes.next() {
            if node.replace_effects || nodes.peek().is_none() {
                found = Some((id, node));
                break;
            }
        }
        found.into_iter().flat_map(move |(id, node)| {
            let run = node.effects.iter().filter(|slot| !slot.rendered);
            run.filter_map(move |slot| Some((id, slot.index, self.effect(slot.effect)?)))
        })
    }

    /// Whether the media of an object is brought to the loudness of the others: as the nearest that has a setting of its own
    /// says, else the topmost.
    pub fn is_normalised(&self, id: u32) -> bool {
        let mut nodes = self.objects_above(id).peekable();
        while let Some((_, node)) = nodes.next() {
            if node.loudness.own || nodes.peek().is_none() {
                return node.loudness.normalised;
            }
        }
        false
    }

    /// Whether an effect of a node is switched off now, by its curve if it has one.
    pub fn is_bypassed(&self, node: u32, slot: u8) -> bool {
        let Some(node) = self.objects.get(&node).and_then(Object::node) else { return false };
        let of = u32::from(property::BYPASS_EFFECT + slot);
        match node.curves.iter().find(|c| c.property == of) {
            Some(curve) => curve.curve.at(self.parameter(curve.parameter)) >= 0.5,
            None => node.effects.iter().any(|e| e.index == slot && e.bypassed),
        }
    }

    /// Something plays through the buses of an object.
    pub fn plays(&mut self, id: u32) {
        let buses: Vec<u32> = self.buses_above(id).map(|(bus, _)| bus).collect();
        self.ducks.playing.extend(buses);
    }

    fn parameter(&self, id: u32) -> f32 {
        let own = self.game_objects.get(&self.current).and_then(|o| o.parameters.get(&id));
        if own.is_none() {
            if let Some(ramp) = self.ramps.get(&id) {
                let gone = (self.now - ramp.since) as f32 / ramp.time.max(1) as f32;
                return if gone >= 1.0 { ramp.to } else { ramp.from + (ramp.to - ramp.from) * shape(ramp.curve, gone) };
            }
        }
        own.or_else(|| self.parameters.get(&id)).copied().unwrap_or(0.0)
    }

    /// Set a state group to a state.
    ///
    /// **PROVISIONAL**: a change is made at once also on music, where the bank can have it wait for a beat or a cue, and
    /// goes evenly in decibels.
    fn set_state(&mut self, group: u32, state: u32) {
        let now = self.now;
        let old = self.states.get(&group);
        if old.is_some_and(|old| old.state == state) {
            return;
        }
        let from = old.map_or(NO_STATE, |old| old.state);
        // The groups' times write 0 for no state.
        let key = |state| if state == NO_STATE { 0 } else { state };
        let time = self.state_times.get(&group).map_or(0, |times| times.time(key(from), key(state)));
        let mut before: Vec<(u32, f32)> = Vec::new();
        if let Some(old) = old {
            let states = old.before.iter().map(|b| b.0).filter(|b| *b != old.state).chain([old.state]);
            before = states.map(|s| (s, old.share(s, now))).filter(|(_, share)| *share > 0.0).collect();
        }
        self.states.insert(group, StateChange { state, before, since: now, time: frames(time.into()) as u64 });
    }

    /// The states that change a node now, by what they set and how much of it applies.
    fn state_shares<'a>(&'a self, node: &'a Node) -> impl Iterator<Item = (&'a Properties, f32)> {
        node.states.iter().flat_map(move |group| {
            let change = self.states.get(&group.group);
            group.states.iter().filter_map(move |(state, object)| {
                let share = change?.share(*state, self.now);
                match self.objects.get(object) {
                    Some(Object::State(set)) if share > 0.0 => Some((set, share)),
                    _ => None,
                }
            })
        })
    }

    /// What a node by itself does to the gain, the pitch and the low-pass value of what plays through it.
    fn own_mix(&self, id: u32, node: &Node) -> (f32, f32, f32) {
        let value = |id| node.properties.float(id).unwrap_or(0.0);
        let mut decibels = value(property::VOLUME) + value(property::BUS_VOLUME) + value(property::MAKEUP);
        let (mut gain, mut cents, mut low_pass) = (self.ducks.gain(id), value(property::PITCH), value(property::LOW_PASS));
        for curve in &node.curves {
            let y = curve.curve.at(self.parameter(curve.parameter));
            match u8::try_from(curve.property) {
                Ok(property::VOLUME | property::BUS_VOLUME) if curve.curve.scaling == 2 => gain *= 1.0 + y,
                Ok(property::VOLUME | property::BUS_VOLUME) => decibels += y,
                Ok(property::PITCH) => cents += y,
                Ok(property::LOW_PASS) => low_pass += y,
                _ => {}
            }
        }
        // What the groups' states set is added, sliding from one state's to the next's over the group's time.
        for (state, share) in self.state_shares(node) {
            let value = |id| state.float(id).unwrap_or(0.0) * share;
            decibels += value(property::VOLUME) + value(property::BUS_VOLUME);
            cents += value(property::PITCH);
            low_pass += value(property::LOW_PASS);
        }
        for (parameter, curve) in self.blends.get(&id).into_iter().flatten() {
            gain *= curve.at(self.parameter(*parameter));
        }
        if self.muted.contains(&id) {
            gain = 0.0;
        }
        (gain.max(0.0) * 10f32.powf(decibels / 20.0), cents, low_pass)
    }

    /// The gain of a bus with effects and those it plays into, up to the next that has some, and that one.
    pub fn mix_bus(&self, bus: u32) -> (f32, Option<u32>) {
        let mut gain = 1.0;
        for (id, node) in self.chain(bus) {
            if id != bus && self.effect_buses.contains(&id) {
                return (gain, Some(id));
            }
            gain *= self.own_mix(id, node).0;
        }
        (gain, None)
    }

    /// How an object sounds, with all that is above it and from where the game object it plays on is. The buses' filter
    /// and pitch are the voices', wherever their effects are.
    pub fn mix(&self, id: u32) -> Mix {
        let (mut gain, mut cents, mut low_pass) = (1.0, 0.0, 0.0);
        let (mut placed, mut bus) = (None, None);
        for (id, node) in self.chain(id) {
            placed = placed.or(node.positioning.map(|positioning| (positioning, node)));
            if bus.is_none() && self.effect_buses.contains(&id) {
                bus = Some(id);
            }
            let own = self.own_mix(id, node);
            if bus.is_none() {
                gain *= own.0;
            }
            cents += own.1;
            low_pass += own.2;
        }
        let mut panning = Panning::Flat;
        if let Some((_, node)) = placed.filter(|(p, _)| p.pan) {
            let share = |id| ((node.properties.float(id).unwrap_or(0.0) + 100.0) / 200.0).clamp(0.0, 1.0);
            panning = Panning::Between { side: share(property::PAN_SIDE), front: share(property::PAN_FRONT) };
        }
        if let Some((positioning, _)) = placed.filter(|(p, _)| p.in_world) {
            // One never placed is right in front (FUN_140343380).
            let place = self.game_objects.get(&self.current).and_then(|o| o.place).unwrap_or_default();
            let mut spread = 0.0;
            if let Some(Object::Attenuation(a)) = self.objects.get(&positioning.attenuation) {
                let at = |curve: &Option<Curve>| curve.as_ref().map_or(0.0, |curve| curve.at(place.distance));
                gain *= a.volume.as_ref().map_or(1.0, |curve| curve.gain(place.distance));
                low_pass = at(&a.low_pass).max(low_pass);
                spread = at(&a.spread);
            }
            if positioning.spatialise {
                panning = Panning::From { azimuth: place.azimuth, spread };
            }
        }
        Mix { gain, cents, low_pass, panning, bus }
    }

    /// The gain, the cents and the low-pass value a sound that starts is offset by, from the random ranges of it and those
    /// above it.
    pub fn random_offsets(&mut self, id: u32) -> (f32, f32, f32) {
        let ranges = |property| -> Vec<(f32, f32)> {
            self.chain(id).filter_map(|(_, node)| node.ranges.float(property)).collect()
        };
        let [volumes, pitches, filters] = [property::VOLUME, property::PITCH, property::LOW_PASS].map(ranges);
        let mut sum = |ranges: Vec<(f32, f32)>| ranges.into_iter().map(|(low, high)| self.random(low, high)).sum::<f32>();
        let (decibels, cents, low_pass) = (sum(volumes), sum(pitches), sum(filters));
        (10f32.powf(decibels / 20.0), cents, low_pass)
    }

    fn group_value(&self, state: bool, group: u32) -> Option<u32> {
        if state {
            return Some(self.states.get(&group).map_or(NO_STATE, |change| change.state));
        }
        if let Some(follower) = self.followers.get(&group) {
            return follower.switch(self.parameter(follower.parameter));
        }
        self.game_objects.get(&self.current)?.switches.get(&group).copied()
    }

    /// The child a music switch's tree leads to: at each group the entry for its value, or the one for any (key 0).
    fn music_switch(&self, switch: &MusicSwitch) -> Option<u32> {
        let mut at = *switch.tree.first()?;
        for (group, state) in &switch.groups {
            let (first, count) = ((at.1 & 0xffff) as usize, (at.1 >> 16) as usize);
            let entries = switch.tree.get(first..first + count)?;
            let value = self.group_value(*state, *group).unwrap_or(0);
            at = *entries.iter().find(|e| e.0 == value).or_else(|| entries.iter().find(|e| e.0 == 0))?;
        }
        Some(at.1)
    }

    /// Start an object, `None` when it plays nothing. Its own delay is waited for first (`0x14084ed4b`).
    fn start(&mut self, id: u32, depth: usize) -> Option<Play> {
        let node = self.objects.get(&id)?.node()?;
        let delay = node.properties.float(property::INITIAL_DELAY).unwrap_or(0.0);
        let range = node.ranges.float(property::INITIAL_DELAY);
        let delay = delay + range.map_or(0.0, |(low, high)| self.random(low, high));
        let play = self.start_now(id, depth)?;
        let wait = frames(f64::from(delay) * 1000.0);
        Some(if wait == 0 { play } else { Play::Delayed(wait, Box::new(play)) })
    }

    fn start_now(&mut self, id: u32, depth: usize) -> Option<Play> {
        if depth > MAX_DEPTH {
            return None;
        }
        // What to do is worked out first, as starting the children changes the world.
        let children = match self.objects.get(&id)? {
            Object::Sound(node, source) => {
                let loops = node.properties.int(property::LOOP).unwrap_or(1);
                if !source.is_file() {
                    return None;
                }
                let media = MediaRef::of(source);
                return Some(Play::Voice(Voice::new(self, id, media, Stretch::default(), loops).limited()));
            }
            Object::RanSeq(_, list) => {
                let list = list.clone();
                if list.continuous {
                    return Some(Play::List(Box::new(List::new(self, list, depth))));
                }
                let weights: Vec<u32> = list.playlist.iter().map(|e| e.1).collect();
                let mut picker = self.pickers.remove(&id).unwrap_or_default();
                let pick = picker.pick(&weights, list.sequence, list.shuffle, list.avoid_repeat.into(), self);
                self.pickers.insert(id, picker);
                return self.start(list.playlist[pick?].0, depth + 1);
            }
            Object::Switch(_, switch) => {
                let listed = |value: &u32| *value != NO_STATE || switch.values.iter().any(|v| v.0 == NO_STATE);
                let value = self.group_value(switch.state, switch.group).filter(listed).unwrap_or(switch.default);
                switch.values.iter().find(|v| v.0 == value)?.1.clone()
            }
            Object::Blend(_, children, _) => children.clone(),
            Object::Segment(..) => return Some(Play::Music(Box::new(Music::new(self, Cursor::Once(Some(id)))))),
            Object::MusicPlaylist(_, items) => {
                let playlist = Playlist::new(items.clone());
                return Some(Play::Music(Box::new(Music::new(self, Cursor::Playlist(playlist)))));
            }
            Object::MusicSwitch(_, switch) => {
                let (switch, child) = (switch.clone(), self.music_switch(switch));
                let current = child.and_then(|child| self.start(child, depth + 1));
                return Some(Play::Follow(Box::new(Follow::new(switch, child, current, depth))));
            }
            Object::Action(_)
            | Object::Event(_)
            | Object::Mixer(_)
            | Object::Bus(..)
            | Object::Effect(_)
            | Object::Track(..)
            | Object::Attenuation(_)
            | Object::State(_) => return None,
        };
        let children: Vec<Play> = children.into_iter().filter_map(|c| self.start(c, depth + 1)).collect();
        (!children.is_empty()).then_some(Play::Together(children))
    }
}

/// Something playing.
enum Play {
    Voice(Voice),
    /// Some frames from now.
    Delayed(usize, Box<Play>),
    /// All at once, over when the last one is.
    Together(Vec<Play>),
    List(Box<List>),
    Music(Box<Music>),
    Follow(Box<Follow>),
}

impl Play {
    /// Add it to the block from frame `from` on. Returns the frame it ended at, if it did.
    fn run(&mut self, world: &mut World, block: &mut Block, from: usize) -> Option<usize> {
        match self {
            Play::Voice(voice) => voice.run(world, block, from),
            Play::Delayed(wait, play) => {
                let room = block.frames() - from.min(block.frames());
                if *wait >= room {
                    *wait -= room;
                    return None;
                }
                play.run(world, block, from + std::mem::take(wait))
            }
            Play::Together(all) => run_all(all, world, block, from),
            Play::List(list) => list.run(world, block, from),
            Play::Music(music) => music.run(world, block, from),
            Play::Follow(follow) => follow.run(world, block, from),
        }
    }

    /// Tell music to end at its segment's exit cue, or to go on after all. False for what has no such thing.
    fn finish(&mut self, finish: bool) -> bool {
        match self {
            Play::Music(music) => music.finish(finish),
            Play::Follow(follow) => return follow.finish(finish),
            Play::Delayed(_, play) => return play.finish(finish),
            Play::Voice(_) | Play::Together(_) | Play::List(_) => return false,
        }
        true
    }

    /// For music, where in the last block its last exit cue was, if it is past that.
    fn left(&self) -> Option<usize> {
        match self {
            Play::Music(music) => music.left(),
            Play::Follow(follow) => follow.left(),
            Play::Delayed(_, play) => play.left(),
            Play::Voice(_) | Play::Together(_) | Play::List(_) => None,
        }
    }

    /// Whether the media it starts with is here. Asking also keeps that from being dropped.
    fn ready(&self, world: &mut World) -> bool {
        match self {
            Play::Voice(voice) => voice.ready(world),
            Play::Delayed(_, play) => play.ready(world),
            Play::Together(all) => all.iter().filter(|play| !play.ready(world)).count() == 0,
            Play::List(list) => list.next.as_ref().is_none_or(|next| next.ready(world)),
            Play::Music(music) => music.ready(world),
            Play::Follow(follow) => follow.current.as_ref().is_none_or(|current| current.play.ready(world)),
        }
    }
}

/// Something playing with a gain of its own, that fades in and out.
struct Faded {
    /// The gain, and how much it changes each frame until it reaches 1 or, stopping, 0.
    gain: f32,
    slope: f32,
    play: Play,
}

impl Faded {
    /// Fading in over some frames.
    fn new(play: Play, fade: usize) -> Faded {
        let (gain, slope) = if fade == 0 { (1.0, 0.0) } else { (0.0, 1.0 / fade as f32) };
        Faded { gain, slope, play }
    }

    fn stopping(&self) -> bool {
        self.slope < 0.0
    }

    /// Fade out over some frames. One that is already stopping sooner goes on doing so.
    fn stop(&mut self, fade: usize) {
        self.slope = self.slope.min(-self.gain / fade.max(1) as f32);
    }

    /// As [`Play::run`]; it also ends once it has faded out.
    fn run(&mut self, world: &mut World, block: &mut Block, from: usize) -> Option<usize> {
        let frames = block.frames();
        let end = (self.gain + self.slope * frames.saturating_sub(from) as f32).clamp(0.0, 1.0);
        let fade = (block.fade.0 * self.gain, block.fade.1 * end);
        let stopping = block.stopping || self.stopping();
        let over = self.play.run(world, &mut Block { mix: &mut *block.mix, fade, stopping }, from);
        self.gain = end;
        if self.slope > 0.0 && end >= 1.0 {
            self.slope = 0.0;
        }
        over.or((self.slope < 0.0 && end <= 0.0).then_some(frames))
    }
}

/// What a [`Follow`] changes over to.
struct Next {
    play: Option<Play>,
    fade_in: usize,
    /// How long the one playing fades out, from when this one's media is here. `None` waits for its exit cue, after
    /// which it rings on.
    fade_out: Option<usize>,
}

/// A music switch container playing: the child its groups' values lead to, changed over as they change. While they lead
/// nowhere it is silent, and goes on.
struct Follow {
    switch: MusicSwitch,
    depth: usize,
    /// The child playing, if any.
    child: Option<u32>,
    current: Option<Faded>,
    /// The child the values led to last.
    wanted: Option<u32>,
    /// That child, until it takes over.
    next: Option<Next>,
    /// Children that fade out or ring on.
    leaving: Vec<Faded>,
    /// Told to end at the exit cue, as [`Play::finish`].
    finishing: bool,
}

impl Follow {
    fn new(switch: MusicSwitch, child: Option<u32>, current: Option<Play>, depth: usize) -> Follow {
        let current = current.map(|play| Faded::new(play, 0));
        Follow { switch, depth, child, current, wanted: child, next: None, leaving: Vec::new(), finishing: false }
    }

    fn finish(&mut self, finish: bool) -> bool {
        self.finishing = finish;
        self.next.is_none() && self.finish_current(finish)
    }

    fn finish_current(&mut self, finish: bool) -> bool {
        self.current.as_mut().is_some_and(|current| current.play.finish(finish))
    }

    /// As [`Play::left`]: not while there is more to come.
    fn left(&self) -> Option<usize> {
        if self.next.is_some() { None } else { self.current.as_ref()?.play.left() }
    }

    /// Look the values up again, and see to the change if they now lead to another child.
    ///
    /// **PROVISIONAL**: transitions that wait for a beat, a bar or a grid (2 to 5) are made at once.
    fn look(&mut self, world: &mut World) {
        let wanted = world.music_switch(&self.switch);
        if std::mem::replace(&mut self.wanted, wanted) == wanted {
            return;
        }
        self.next = None;
        if wanted == self.child {
            self.finish_current(self.finishing);
            return;
        }
        let play = wanted.and_then(|wanted| world.start(wanted, self.depth + 1));
        let rule = self.switch.transition(self.child.unwrap_or(0), wanted.unwrap_or(0));
        let (fade_out, fade_in, sync) = rule.map_or((0, 0, 0), |t| (t.fade_out, t.fade_in, t.sync));
        let fade = |ms: u32| frames(ms.into());
        self.next = Some(if sync == SYNC_EXIT_CUE && self.finish_current(true) {
            Next { play, fade_in: fade(fade_in), fade_out: None }
        } else {
            let (fade_in, fade_out) = (fade(fade_in.max(SHORTEST_FADE)), fade(fade_out.max(SHORTEST_FADE)));
            Next { play, fade_in, fade_out: Some(fade_out) }
        });
    }

    /// Change over to it.
    fn change(&mut self, next: Next) {
        let old = std::mem::replace(&mut self.current, next.play.map(|play| Faded::new(play, next.fade_in)));
        self.leaving.extend(old.map(|mut old| {
            if let Some(fade_out) = next.fade_out {
                old.stop(fade_out);
            }
            old
        }));
        self.child = self.wanted;
        if self.finishing {
            self.finish_current(true);
        }
    }

    fn run(&mut self, world: &mut World, block: &mut Block, from: usize) -> Option<usize> {
        self.look(world);
        // Asked each time, as that also keeps the media, which may have minutes to wait.
        let ready = (self.next.as_ref()).is_some_and(|next| next.play.as_ref().is_none_or(|play| play.ready(world)));
        if let Some(next) = self.next.take_if(|next| ready && next.fade_out.is_some()) {
            self.change(next);
        }
        let mut end = from;
        self.leaving.retain_mut(|old| match old.run(world, block, from) {
            Some(at) => {
                end = end.max(at);
                false
            }
            None => true,
        });
        // With nothing playing it is only over when told to end.
        let mut over = match &mut self.current {
            Some(current) => current.run(world, block, from),
            None => self.finishing.then_some(from),
        };
        if let Some(at) = over.or(self.current.as_ref().and_then(|current| current.play.left())) {
            if let Some(next) = self.next.take() {
                self.change(next);
                over = self.current.as_mut().and_then(|current| current.run(world, block, at));
            }
        }
        over.filter(|_| self.leaving.is_empty()).map(|at| at.max(end))
    }
}

/// Run all of them and drop those that end. Returns where the last one ended, once none is left.
fn run_all(all: &mut Vec<Play>, world: &mut World, block: &mut Block, from: usize) -> Option<usize> {
    let mut end = from;
    all.retain_mut(|play| match play.run(world, block, from) {
        Some(at) => {
            end = end.max(at);
            false
        }
        None => true,
    });
    all.is_empty().then_some(end)
}

/// A random or sequence container playing its whole list.
struct List {
    settings: RanSeq,
    weights: Vec<u32>,
    depth: usize,
    picker: Picker,
    /// Entries left to start, `None` for ever.
    left: Option<usize>,
    /// The next entry, made ready ahead so that its media is here when it starts.
    next: Option<Play>,
    current: Vec<Play>,
    /// Frames until the next entry starts.
    wait: usize,
}

impl List {
    fn new(world: &mut World, settings: RanSeq, depth: usize) -> List {
        let weights: Vec<u32> = settings.playlist.iter().map(|e| e.1).collect();
        let left = (settings.loops > 0).then_some(usize::from(settings.loops) * weights.len());
        let picker = Picker::default();
        let mut list = List { settings, weights, depth, picker, left, next: None, current: Vec::new(), wait: 0 };
        list.prepare(world);
        list
    }

    fn prepare(&mut self, world: &mut World) {
        let s = &self.settings;
        for _ in 0..MAX_EMPTY {
            if self.left == Some(0) {
                return;
            }
            self.left = self.left.map(|n| n - 1);
            let pick = self.picker.pick(&self.weights, s.sequence, s.shuffle, s.avoid_repeat.into(), world);
            let Some(pick) = pick else { return };
            self.next = world.start(s.playlist[pick].0, self.depth + 1);
            if self.next.is_some() {
                return;
            }
        }
    }

    fn transition(&self, world: &mut World) -> usize {
        let (low, high) = self.settings.transition_range;
        frames(f64::from(self.settings.transition + world.random(low, high)))
    }

    fn run(&mut self, world: &mut World, block: &mut Block, from: usize) -> Option<usize> {
        let ended = run_all(&mut self.current, world, block, from);
        // The next entry may be minutes away: its media has to stay until then.
        if let Some(next) = &self.next {
            next.ready(world);
        }
        let overlap = self.settings.transition_mode == TRANSITION_RATE;
        let mut at = if overlap { from } else { ended? };
        let mut end = ended.unwrap_or(from);
        let mut empty = 0;
        while self.next.is_some() {
            let room = block.frames() - at;
            if self.wait >= room {
                self.wait -= room;
                return None;
            }
            at += std::mem::take(&mut self.wait);
            let mut play = self.next.take()?;
            self.prepare(world);
            match play.run(world, block, at) {
                Some(over) => {
                    empty = if over == at { empty + 1 } else { 0 };
                    if empty > MAX_EMPTY {
                        self.next = None;
                    }
                    end = end.max(over);
                    at = if overlap { at } else { over };
                }
                None => self.current.push(play),
            }
            if overlap {
                // No faster than 100 a second, whatever the data says.
                self.wait = self.transition(world).max(RATE as usize / 100);
            } else {
                if self.settings.transition_mode == TRANSITION_DELAY {
                    self.wait = self.transition(world);
                }
                if !self.current.is_empty() {
                    return None;
                }
            }
        }
        self.current.is_empty().then_some(end)
    }
}

/// What one play action started.
struct Instance {
    handle: Handle,
    object: u64,
    target: u32,
    delay: usize,
    paused: bool,
    play: Faded,
}

/// An event's action waiting for its delay.
struct Pending {
    handle: Handle,
    at: u64,
    object: u64,
    action: Action,
}

/// What tells one posting of an event from the others: whoever posted it keeps one, and so does everything it started.
#[derive(Debug, Clone, Default)]
pub struct Handle(Arc<AtomicBool>);

impl Handle {
    /// The handle of an event with nothing to play ([`Self::is_empty`]).
    pub fn empty() -> Handle {
        Handle(Arc::new(AtomicBool::new(true)))
    }

    /// Whether all the event started is over, for one who holds the only copy outside the engine.
    pub fn is_over(&self) -> bool {
        Arc::strong_count(&self.0) == 1
    }

    /// Whether the banks lack what the event would play: there is no such event, or all it plays is missing. The client
    /// cannot get such an event ready to be posted (`FUN_140345e50`).
    pub fn is_empty(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    fn is(&self, other: &Handle) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

pub struct Engine {
    world: World,
    instances: Vec<Instance>,
    pending: Vec<Pending>,
    swept: u64,
    /// Made anew after a bank is loaded.
    buses: Option<Buses>,
    /// The channels the client's mix would have on this device.
    channels: usize,
}

impl Engine {
    /// `seed` is what the random picks follow from.
    pub fn new(seed: u64) -> Engine {
        Engine {
            world: World::new(seed),
            instances: Vec::new(),
            pending: Vec::new(),
            swept: 0,
            buses: None,
            channels: 2,
        }
    }

    /// Say how many channels the sound device has. The client mixes for as many as six, and though ours is stereo its
    /// compressor goes by the mean over them all, the silent ones too, and so turns down less.
    pub fn set_channels(&mut self, channels: usize) {
        self.channels = if channels >= 6 { 6 } else { 2 };
        self.buses = None;
    }

    /// What Vorbis media is decoded with; without it, only ADPCM plays.
    pub fn set_codebooks(&mut self, codebooks: Arc<Codebooks>) {
        self.world.codebooks = Some(codebooks);
    }

    /// Add a bank's objects.
    pub fn load(&mut self, bank: Bank) {
        if let Some(settings) = bank.settings {
            for (id, value) in settings.parameters {
                self.world.parameters.entry(id).or_insert(value);
            }
            self.world.state_times.extend(settings.state_times);
            self.world.followers.extend(settings.followers);
        }
        for (id, object) in bank.objects {
            if let Object::Blend(_, _, layers) = &object {
                for layer in layers {
                    for (child, curve) in layer.children.iter().filter(|(_, curve)| !curve.points.is_empty()) {
                        self.world.blends.entry(*child).or_default().push((layer.parameter, curve.clone()));
                    }
                }
            }
            self.world.ducks.load(id, &object);
            self.world.objects.insert(id, object);
        }
        let world = &mut self.world;
        let with_effects = world.objects.iter().filter_map(|(id, object)| match object {
            Object::Bus(..) => world.effects_of_bus(*id).any(Effect::is_known).then_some(*id),
            _ => None,
        });
        world.effect_buses = with_effects.collect();
        self.buses = None;
    }

    /// Run an event on a game object. False when there is no such event.
    pub fn post(&mut self, event: u32, object: u64) -> bool {
        self.post_as(&Handle::default(), event, object)
    }

    /// [`Self::post`], with the handle to know it by.
    pub fn post_as(&mut self, handle: &Handle, event: u32, object: u64) -> bool {
        let Some(Object::Event(actions)) = self.world.objects.get(&event) else {
            log::debug!("no event {event}");
            handle.0.store(true, Ordering::Relaxed);
            return false;
        };
        let mut played = actions.iter().filter_map(|id| match self.world.objects.get(id) {
            Some(Object::Action(a)) if a.kind >> 8 == 0x04 => Some(self.world.objects.contains_key(&a.target)),
            _ => None,
        });
        if let Some(first) = played.next() {
            if !first && !played.any(|there| there) {
                handle.0.store(true, Ordering::Relaxed);
            }
        }
        for id in actions.clone() {
            let Some(Object::Action(action)) = self.world.objects.get(&id) else { continue };
            let action = action.clone();
            let delay = action.properties.int(property::DELAY).unwrap_or(0);
            let (low, high) = int_range(&action);
            let offset = self.world.random(low as f32, high as f32);
            let delay = frames(f64::from(delay) + f64::from(offset));
            // A play action's delay is kept to the frame, the others' to the block.
            if action.kind >> 8 == 0x04 {
                self.play(&action, handle, object, delay);
            } else if delay == 0 {
                self.run(&action, object);
            } else {
                let at = self.world.now + delay as u64;
                self.pending.push(Pending { handle: handle.clone(), at, object, action });
            }
        }
        true
    }

    /// Fade out what an event started, over some milliseconds.
    pub fn stop(&mut self, handle: &Handle, fade_ms: u32) {
        let fade = frames(fade_ms.into());
        self.pending.retain(|p| !p.handle.is(handle));
        self.instances.retain_mut(|i| {
            if !i.handle.is(handle) {
                return true;
            }
            i.play.stop(fade);
            fade > 0 && i.delay == 0
        });
    }

    /// Set a state group to a state, by their IDs.
    pub fn set_state(&mut self, group: u32, state: u32) {
        self.world.set_state(group, state);
    }

    /// Set a game parameter by its ID.
    pub fn set_parameter(&mut self, id: u32, value: f32) {
        self.world.ramps.remove(&id);
        self.world.parameters.insert(id, value);
    }

    /// Set a game parameter by its ID for what plays on one game object.
    pub fn set_object_parameter(&mut self, object: u64, id: u32, value: f32) {
        self.world.game_objects.entry(object).or_default().parameters.insert(id, value);
    }

    /// Say where a game object is.
    pub fn set_place(&mut self, object: u64, place: Place) {
        let object = self.world.game_objects.entry(object).or_default();
        object.place = Some(place);
        object.gone = false;
    }

    /// Set a switch group to a switch, by their IDs, for what starts on a game object from now on.
    pub fn set_switch(&mut self, object: u64, group: u32, switch: u32) {
        self.world.game_objects.entry(object).or_default().switches.insert(group, switch);
    }

    /// A game object is gone: what plays on it fades out over some milliseconds.
    pub fn forget(&mut self, object: u64, fade_ms: u32) {
        let fade = frames(fade_ms.into());
        self.pending.retain(|p| p.object != object);
        for i in self.instances.iter_mut().filter(|i| i.object == object) {
            i.play.stop(fade);
        }
        if let Some(object) = self.world.game_objects.get_mut(&object) {
            object.gone = true;
        }
    }

    /// Whether anything started on the object is playing or about to.
    pub fn is_playing(&self, object: u64) -> bool {
        self.instances.iter().any(|i| i.object == object)
    }

    /// The media asked for since the last call.
    pub fn take_requests(&mut self) -> Vec<MediaRef> {
        std::mem::take(&mut self.world.requests)
    }

    /// Hand over requested media, `None` when there is none.
    pub fn supply(&mut self, media: MediaRef, bytes: Option<Media>) {
        let slot = bytes.map_or(Slot::Missing, |bytes| Slot::Here(bytes, self.world.now));
        self.world.media.insert(media, slot);
    }

    fn play(&mut self, action: &Action, handle: &Handle, object: u64, delay: usize) {
        if self.instances.len() >= MAX_PLAYING {
            log::debug!("too much playing to start {}", action.target);
            return;
        }
        self.world.current = object;
        let Some(play) = self.world.start(action.target, 0) else {
            log::debug!("{} plays nothing", action.target);
            return;
        };
        let (handle, play) = (handle.clone(), Faded::new(play, fade_frames(action)));
        self.instances.push(Instance { handle, object, target: action.target, delay, paused: false, play });
    }

    /// Whether an action on `target` is meant for the instance: what it plays, or anything above that.
    /// Not done: stopping only a part of what an action started.
    fn is_for(world: &World, action: &Action, object: u64, instance: &Instance) -> bool {
        let scope = action.kind & 0xff;
        let is_below = |id: u32| instance.target == id || world.chain(instance.target).any(|(above, _)| above == id);
        (scope & 1 == 0 || instance.object == object)
            && match scope {
                0x02 | 0x03 => is_below(action.target),
                0x04 | 0x05 => true,
                0x08 | 0x09 => !action.except.iter().any(|id| is_below(*id)),
                _ => false,
            }
    }

    /// Any action but playing. The low byte of its kind is its scope: an object or all, everywhere or (odd) only on the
    /// game object the event was posted on.
    fn run(&mut self, action: &Action, object: u64) {
        let world = &mut self.world;
        let instances = &mut self.instances;
        match action.kind >> 8 {
            0x01 => {
                let fade = fade_frames(action);
                instances.retain_mut(|i| {
                    if Self::is_for(world, action, object, i) {
                        if fade == 0 || i.delay > 0 {
                            return false;
                        }
                        i.play.stop(fade);
                    }
                    true
                });
            }
            kind @ (0x02 | 0x03) => {
                for i in instances.iter_mut() {
                    if Self::is_for(world, action, object, i) {
                        i.paused = kind == 0x02;
                    }
                }
            }
            0x06 => {
                world.muted.insert(action.target);
            }
            0x07 if action.kind & 0xff == 0x04 => world.muted.clear(),
            0x07 => {
                world.muted.remove(&action.target);
            }
            0x12 => {
                if let Some((group, state)) = action.value {
                    world.set_state(group, state);
                }
            }
            // **PROVISIONAL**: on all game objects, whatever its scope. The two there are, of the loading screen, are.
            0x13 => {
                let Some((to, curve)) = action.parameter else { return };
                let (from, time) = (world.parameter(action.target), fade_frames(action) as u64);
                let ramp = Ramp { from, to, since: world.now, time, curve };
                world.ramps.insert(action.target, ramp);
            }
            0x19 => world.game_objects.entry(object).or_default().switches.extend(action.value),
            kind => log::debug!("action {kind:#x} on {} is not done yet", action.target),
        }
    }

    /// Mix the next frames into `out` (interleaved stereo).
    pub fn render(&mut self, out: &mut [f32]) {
        for block in out.chunks_mut(BLOCK * 2) {
            self.render_block(block);
        }
    }

    fn render_block(&mut self, out: &mut [f32]) {
        let now = self.world.now;
        let (due, later) = std::mem::take(&mut self.pending).into_iter().partition(|p: &Pending| p.at <= now);
        self.pending = later;
        for Pending { object, action, .. } in due {
            self.run(&action, object);
        }

        let count = out.len() / 2;
        let world = &mut self.world;
        world.admissions.wake();
        world.ducks.next(now);
        let mut mix = self.buses.take().unwrap_or_else(|| Buses::new(world, self.channels));
        mix.clear(count);
        self.instances.retain_mut(|i| {
            if i.delay >= count {
                i.delay -= count;
                return true;
            }
            if i.paused {
                return true;
            }
            let from = std::mem::take(&mut i.delay);
            world.current = i.object;
            i.play.run(world, &mut Block { mix: &mut mix, fade: (1.0, 1.0), stopping: false }, from).is_none()
        });
        mix.finish(world, out);
        self.buses = Some(mix);
        for sample in out.iter_mut() {
            *sample = sample.clamp(-1.0, 1.0);
        }

        world.now += count as u64;
        if world.now - self.swept >= SWEEP_MEDIA {
            self.swept = world.now;
            let now = world.now;
            world.media.retain(|_, slot| !matches!(slot, Slot::Here(_, used) if now - *used > KEEP_MEDIA));
            let instances = &self.instances;
            world.game_objects.retain(|id, object| !object.gone || instances.iter().any(|i| i.object == *id));
        }
    }
}

fn fade_frames(action: &Action) -> usize {
    frames(f64::from(action.properties.int(property::TRANSITION).unwrap_or(0)))
}

/// The range an action's delay is offset by, in milliseconds.
fn int_range(action: &Action) -> (i32, i32) {
    (action.ranges.0.iter()).find(|r| r.0 == property::DELAY).map_or((0, 0), |r| (r.1 as i32, r.2 as i32))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decoder::tests::flat;
    use crate::hirc::{Clip, Ducking, Layer, Positioning, ParameterCurve, PlaylistItem, Ranges, Segment, StateGroup, Switch, Track, Transition};

    const CENTRE: f32 = std::f32::consts::FRAC_1_SQRT_2;
    const VALUE: i16 = 16384;

    fn node(parent: u32, properties: &[(u8, u32)]) -> Node {
        Node { parent, properties: Properties(properties.to_vec()), ..Node::default() }
    }

    fn sound(id: u32, node: Node) -> (u32, Object) {
        (id, Object::Sound(node, Source { plugin: 0x2_0001, streaming: 1, id, file: id }))
    }

    /// Event `id` running one action on `target`.
    fn event(id: u32, kind: u16, target: u32, properties: &[(u8, u32)]) -> Vec<(u32, Object)> {
        let properties = Properties(properties.to_vec());
        let action = Action { kind, target, properties, ..Action::default() };
        vec![(id, Object::Event(vec![id + 1000])), (id + 1000, Object::Action(action))]
    }

    fn engine(objects: Vec<(u32, Object)>) -> Engine {
        let mut engine = Engine::new(7);
        engine.load(Bank { objects, ..Bank::default() });
        engine
    }

    fn supply(engine: &mut Engine, media: MediaRef) {
        engine.supply(media, Some(Media::whole(flat(&vec![VALUE; media.id as usize], RATE))));
    }

    /// Render `n` frames and return the left side, with every media asked for a flat tone of 64 * its ID frames.
    fn left(engine: &mut Engine, n: usize) -> Vec<f32> {
        for media in engine.take_requests() {
            supply(engine, media);
        }
        let mut out = vec![0.0; n * 2];
        engine.render(&mut out);
        out.iter().step_by(2).map(|v| v / CENTRE).collect()
    }

    /// The lengths of the stretches of sound and silence, as +frames and -frames.
    fn runs(samples: &[f32]) -> Vec<i32> {
        let mut runs: Vec<i32> = Vec::new();
        for v in samples {
            let step = if v.abs() > 0.01 { 1 } else { -1 };
            match runs.last_mut() {
                Some(run) if run.signum() == step => *run += step,
                _ => runs.push(step),
            }
        }
        runs
    }

    #[test]
    fn plays_a_sound_once_at_its_volume() {
        let mut objects = event(1, 0x403, 2, &[]);
        objects.push(sound(2, Node { bus: 9, ..node(3, &[(property::VOLUME, (-6.0206f32).to_bits())]) }));
        objects.push((3, Object::Mixer(node(0, &[(property::VOLUME, 12.0412f32.to_bits())]))));
        objects.push((9, Object::Bus(node(0, &[(property::BUS_VOLUME, (-6.0206f32).to_bits())]), Ducking::default())));
        let mut e = engine(objects);
        assert!(e.post(1, 0) && !e.post(77, 0));
        // Nothing is heard, or lost, until the media is here.
        assert!(e.is_playing(0));
        let out = left(&mut e, 1000);
        assert_eq!(runs(&out), [128, -872]);
        assert!((out[64] - 0.5).abs() < 0.01, "{}", out[64]);
        assert!(!e.is_playing(0));
    }

    /// Two sounds in a container that a switch picks from, heard from where their game object is.
    fn placed() -> Engine {
        let curve = |points: &[(f32, f32)], scaling| {
            Some(Curve { scaling, points: points.iter().map(|(x, y)| (*x, *y, 4)).collect() })
        };
        let attenuation = crate::hirc::Attenuation {
            volume: curve(&[(0.0, 0.0), (40.0, -1.0)], 2),
            ..Default::default()
        };
        let positioning = Some(Positioning { in_world: true, attenuation: 8, spatialise: true, pan: false });
        let switch = Switch { group: 5, default: 1, values: vec![(1, vec![3]), (2, vec![4])], ..Switch::default() };
        let mut objects = event(1, 0x403, 2, &[]);
        objects.push((2, Object::Switch(Node { positioning, ..Node::default() }, switch)));
        objects.extend([sound(3, node(2, &[])), sound(4, node(2, &[]))]);
        objects.push((8, Object::Attenuation(attenuation)));
        engine(objects)
    }

    #[test]
    fn a_place_sets_volume_and_side() {
        let mut e = placed();
        e.post(1, 6);
        e.set_place(6, Place { distance: 20.0, azimuth: -std::f32::consts::FRAC_PI_4 });
        left(&mut e, 0);
        let mut out = [0.0; 200];
        e.render(&mut out);
        assert!((out[100] - 0.25).abs() < 0.01 && out[101].abs() < 1e-3, "{:?}", &out[100..102]);

        // It is followed, sliding there over a block; past the curve's end there is nothing to hear.
        let mut e = placed();
        e.post(1, 6);
        left(&mut e, 10);
        e.set_place(6, Place { distance: 50.0, azimuth: 0.0 });
        let out = left(&mut e, 100);
        assert!(out[1] > 0.4 && out[99] < 0.01, "{} {}", out[1], out[99]);
    }

    #[test]
    fn switches_are_their_game_objects_own() {
        let mut e = placed();
        e.set_switch(6, 5, 2);
        e.post(1, 6);
        e.post(1, 7);
        let mut asked: Vec<u32> = e.take_requests().iter().map(|m| m.id).collect();
        asked.sort();
        assert_eq!(asked, [3, 4]);
    }

    #[test]
    fn a_switch_can_follow_its_objects_parameter() {
        let mut e = placed();
        let follower = Follower { parameter: 9, steps: vec![(0.0, 1), (0.5, 2)] };
        let settings = crate::bank::GlobalSettings { followers: HashMap::from([(5, follower)]), ..Default::default() };
        e.load(Bank { settings: Some(settings), ..Bank::default() });
        e.set_object_parameter(6, 9, 0.6);
        e.post(1, 6);
        e.post(1, 7);
        let mut asked: Vec<u32> = e.take_requests().iter().map(|m| m.id).collect();
        asked.sort();
        assert_eq!(asked, [3, 4]);
    }

    #[test]
    fn a_forgotten_object_falls_silent() {
        let mut e = placed();
        e.set_place(6, Place::default());
        e.post(1, 6);
        e.post(1, 7);
        left(&mut e, 1);
        e.forget(6, 0);
        left(&mut e, 1);
        assert!(!e.is_playing(6) && e.is_playing(7));
    }

    #[test]
    fn missing_media_ends_and_is_asked_for_once() {
        let mut objects = event(1, 0x403, 2, &[]);
        objects.push(sound(2, Node::default()));
        let mut e = engine(objects);
        e.post(1, 0);
        let mut out = [0.0; 2000];
        e.render(&mut out);
        assert!(e.is_playing(0));
        assert_eq!(e.take_requests(), [MediaRef { bank: 0, id: 2 }]);
        e.supply(MediaRef { bank: 0, id: 2 }, None);
        e.render(&mut out);
        assert!(!e.is_playing(0) && e.take_requests().is_empty());
    }

    #[test]
    fn delays_and_loops_to_the_frame() {
        let mut objects = event(1, 0x403, 2, &[(property::DELAY, 100)]);
        objects.push(sound(2, node(0, &[(property::LOOP, 3)])));
        let mut e = engine(objects);
        e.post(1, 0);
        assert_eq!(runs(&left(&mut e, 6000)), [-4800, 384, -816]);
    }

    #[test]
    fn resamples_to_the_mix() {
        let mut objects = event(1, 0x403, 2, &[]);
        objects.push(sound(2, node(0, &[(property::PITCH, (-1200.0f32).to_bits())])));
        let mut e = engine(objects);
        e.post(1, 0);
        let media = e.take_requests()[0];
        e.supply(media, Some(Media::whole(flat(&[VALUE; 10], RATE / 2))));
        // Half the rate and an octave down: four times as long.
        assert_eq!(runs(&left(&mut e, 4000)), [2560, -1440]);
    }

    #[test]
    fn stops_by_target_scope_and_fade() {
        let mut objects = event(1, 0x403, 4, &[]);
        objects.extend(event(2, 0x103, 3, &[(property::TRANSITION, 10)]));
        objects.extend(event(5, 0x105, 0, &[]));
        objects.push(sound(4, node(3, &[(property::LOOP, 0)])));
        objects.push((3, Object::Mixer(Node::default())));
        let mut e = engine(objects);
        e.post(1, 10);
        e.post(1, 11);
        left(&mut e, 512);
        // Only on its own game object, by the parent of what plays.
        e.post(2, 10);
        let out = left(&mut e, 1024);
        assert!(!e.is_playing(10) && e.is_playing(11));
        assert!((out[0] - 1.0).abs() < 0.02 && (out[240] - 0.75).abs() < 0.02 && (out[900] - 0.5).abs() < 0.02);
        e.post(5, 10);
        assert!(e.is_playing(11));
        e.post(5, 11);
        assert!(!e.is_playing(11));
    }

    #[test]
    fn a_limit_refuses_the_newest_or_ends_the_oldest() {
        use crate::hirc::VoiceLimit;
        let with = |rule: VoiceLimit| {
            let mut objects = event(1, 0x403, 2, &[]);
            objects.extend(event(5, 0x403, 6, &[]));
            // Its own number does not count below a parent's.
            objects.push(sound(2, Node { limit: VoiceLimit { most: 9, ..rule }, ..node(3, &[(property::LOOP, 0)]) }));
            objects.push(sound(6, node(3, &[(property::LOOP, 0)])));
            objects.push((3, Object::Mixer(Node { limit: rule, ..Node::default() })));
            engine(objects)
        };
        let one = VoiceLimit { most: 1, everywhere: true, drops_newest: true, ..Default::default() };
        let playing = |e: &mut Engine| {
            // They are let in as they first run.
            left(e, 1);
            let silent = |i: &Instance| match &i.play.play {
                Play::Voice(voice) => voice.is_silent().unwrap(),
                _ => unreachable!(),
            };
            e.instances.iter().map(|i| (i.target, i.object, silent(i))).collect::<Vec<_>>()
        };
        // The level-up's announcer: a second line while the first is spoken, on whatever object, is not.
        let mut e = with(one);
        for (event, object) in [(1, 7), (1, 7), (5, 8)] {
            e.post(event, object);
        }
        assert_eq!(playing(&mut e), [(2, 7, false)]);
        // Counted by game object.
        let mut e = with(VoiceLimit { everywhere: false, ..one });
        for object in [7, 8, 8] {
            e.post(1, object);
        }
        assert_eq!(playing(&mut e), [(2, 7, false), (2, 8, false)]);
        // The oldest goes, and is out within a block.
        let mut e = with(VoiceLimit { drops_newest: false, ..one });
        e.post(1, 7);
        left(&mut e, 1);
        e.post(5, 7);
        left(&mut e, 2 * BLOCK);
        assert_eq!(playing(&mut e), [(6, 7, false)]);
        // Kept running unheard until there is room.
        let mut e = with(VoiceLimit { keeps_silent: true, ..one });
        e.post(1, 7);
        e.post(5, 8);
        left(&mut e, 1);
        assert_eq!(playing(&mut e), [(2, 7, false), (6, 8, true)]);
        e.forget(7, 0);
        left(&mut e, 2 * BLOCK);
        assert_eq!(playing(&mut e), [(6, 8, false)]);
    }

    #[test]
    fn exceptions_go_on_playing() {
        let mut objects = event(1, 0x403, 4, &[]);
        objects.extend(event(2, 0x403, 5, &[]));
        objects.extend(event(3, 0x109, 0, &[]));
        if let Some((_, Object::Action(action))) = objects.last_mut() {
            action.except = vec![5];
        }
        objects.extend([sound(4, node(0, &[(property::LOOP, 0)])), sound(5, node(0, &[(property::LOOP, 0)]))]);
        let mut e = engine(objects);
        e.post(1, 0);
        e.post(2, 0);
        e.post(3, 0);
        assert_eq!(e.instances.iter().map(|i| i.target).collect::<Vec<_>>(), [5]);
    }

    #[test]
    fn parameters_move_the_volume_through_the_buses() {
        let curve = Curve { scaling: 2, points: vec![(0.0, -1.0, 4), (1.0, 0.0, 4)] };
        let bus = Node { curves: vec![ParameterCurve { parameter: 50, property: 4, curve }], ..Node::default() };
        let mut objects = event(1, 0x403, 2, &[]);
        objects.push(sound(2, Node { bus: 9, ..node(0, &[(property::LOOP, 0)]) }));
        objects.push((9, Object::Bus(Node { bus: 10, ..Node::default() }, Ducking::default())));
        objects.push((10, Object::Bus(bus, Ducking::default())));
        let mut e = engine(objects);
        e.set_parameter(50, 1.0);
        e.post(1, 0);
        assert!((left(&mut e, 512)[500] - 0.5).abs() < 0.01);
        e.set_parameter(50, 0.5);
        // Another object's own value is not this one's.
        e.set_object_parameter(99, 50, 1.0);
        // It slides there, over a block.
        let out = left(&mut e, 1024);
        assert!((out[256] - 0.375).abs() < 0.01 && (out[1000] - 0.25).abs() < 0.01);
    }

    fn list(settings: RanSeq) -> Vec<(u32, Object)> {
        let mut objects = event(1, 0x403, 2, &[]);
        objects.push((2, Object::RanSeq(Node::default(), RanSeq { playlist: vec![(3, 1), (5, 1)], ..settings })));
        objects.extend([sound(3, node(2, &[])), sound(5, node(2, &[]))]);
        objects
    }

    #[test]
    fn sequences_play_on_to_the_frame() {
        // With the media there from the start, as an entry is over before the next one's could arrive.
        let engine = |objects| {
            let mut e = engine(objects);
            for id in [3, 5] {
                supply(&mut e, MediaRef { bank: 0, id });
            }
            e
        };
        let settings = RanSeq { loops: 2, sequence: true, continuous: true, ..RanSeq::default() };
        let mut e = engine(list(settings.clone()));
        e.post(1, 0);
        assert_eq!(runs(&left(&mut e, 2000)), [2 * (192 + 320), -976]);
        assert!(!e.is_playing(0));

        let delayed = RanSeq { transition_mode: TRANSITION_DELAY, transition: 10.0, ..settings.clone() };
        let mut e = engine(list(delayed));
        e.post(1, 0);
        assert_eq!(runs(&left(&mut e, 3000)), [192, -480, 320, -480, 192, -480, 320, -536]);

        // Started every 20 ms, whatever is still playing.
        let rated = RanSeq { transition_mode: TRANSITION_RATE, transition: 20.0, ..settings };
        let mut e = engine(list(rated));
        e.post(1, 0);
        assert_eq!(runs(&left(&mut e, 4000)), [192, -768, 320, -640, 192, -768, 320, -800]);
    }

    #[test]
    fn step_containers_play_the_next_one_each_time() {
        let mut e = engine(list(RanSeq { sequence: true, ..RanSeq::default() }));
        let lengths: Vec<i32> = (0..3)
            .map(|_| {
                e.post(1, 0);
                runs(&left(&mut e, 512))[0]
            })
            .collect();
        assert_eq!(lengths, [192, 320, 192]);
    }

    #[test]
    fn random_picks_avoid_the_last_and_shuffle() {
        let mut world = World::new(3);
        let mut picker = Picker::default();
        let picks: Vec<_> = (0..200).map(|_| picker.pick(&[1, 1, 1], false, false, 1, &mut world).unwrap()).collect();
        assert!(picks.windows(2).all(|w| w[0] != w[1]));
        assert!((0..3).all(|i| picks.contains(&i)));
        let mut picker = Picker::default();
        for _ in 0..20 {
            let mut round: Vec<_> = (0..4).map(|_| picker.pick(&[1; 4], false, true, 0, &mut world).unwrap()).collect();
            round.sort_unstable();
            assert_eq!(round, [0, 1, 2, 3]);
        }
        assert_eq!(Picker::default().pick(&[7], false, false, 5, &mut world), Some(0));
    }

    #[test]
    fn states_choose_and_blends_mix() {
        let mut objects = event(1, 0x403, 2, &[]);
        objects.extend(event(6, 0x1204, 0, &[]));
        if let Some((_, Object::Action(action))) = objects.last_mut() {
            action.value = Some((70, 71));
        }
        let switch = Switch { state: true, group: 70, default: 72, values: vec![(71, vec![4]), (72, vec![3])] };
        objects.push((2, Object::Switch(Node::default(), switch)));
        let half = Curve { scaling: 0, points: vec![(0.0, 0.5, 4)] };
        let layers = vec![Layer { parameter: 1, children: vec![(5, half)] }];
        objects.push((4, Object::Blend(Node::default(), vec![5, 8], layers)));
        objects.extend([3, 5, 8].map(|id| sound(id, node(if id == 3 { 2 } else { 4 }, &[]))));
        let mut e = engine(objects);
        e.post(1, 0);
        assert_eq!(runs(&left(&mut e, 512))[0], 192);
        e.post(6, 0);
        e.post(1, 0);
        let out = left(&mut e, 600);
        assert!((out[100] - 0.75).abs() < 0.01 && (out[400] - 0.5).abs() < 0.01);
    }

    #[test]
    fn music_segments_follow_at_the_exit_cue() {
        let ms = |frames: f64| frames * 1000.0 / f64::from(RATE);
        let segment = |track: u32, exit: f64| {
            let markers = vec![(1, 0.0), (2, ms(exit))];
            Object::Segment(Node::default(), vec![track], Segment { duration: ms(1000.0), markers })
        };
        let track = |parent: u32, source: u32, trim: f64| {
            let clip = Clip { source, duration: ms(f64::from(source) * 64.0), end_trim: ms(trim), ..Clip::default() };
            let source = Source { plugin: 0x2_0001, streaming: 1, id: source, file: source };
            Object::Track(node(parent, &[]), Track { sources: vec![source], clips: vec![clip] })
        };
        let item = |segment, children, loops| PlaylistItem { segment, children, loops, ..PlaylistItem::default() };
        let mut objects = event(1, 0x403, 2, &[]);
        objects.push((2, Object::MusicPlaylist(Node::default(), vec![item(0, 2, 2), item(3, 0, 1), item(4, 0, 1)])));
        objects.extend([(3, segment(13, 600.0)), (4, segment(14, 700.0))]);
        // The first rings on past its exit cue, the second loops its media to its clip's end.
        objects.extend([(13, track(3, 10, 0.0)), (14, track(4, 5, 100.0))]);
        let mut e = engine(objects);
        e.post(1, 0);
        let out = left(&mut e, 3000);
        assert_eq!(runs(&out), [1020, -280, 1020, -680]);
        assert!((out[620] - 1.0).abs() < 0.01 && (out[700] - 0.5).abs() < 0.01);
        assert!(!e.is_playing(0));
    }

    #[test]
    fn a_handle_knows_when_its_event_is_over() {
        let mut objects = event(1, 0x403, 2, &[(property::DELAY, 10)]);
        objects.extend(event(3, 0x403, 4, &[]));
        objects.extend([sound(2, Node::default()), sound(4, node(0, &[(property::LOOP, 0)]))]);
        let mut e = engine(objects);
        let [once, forever, none] = [1, 3, 77].map(|event| {
            let handle = Handle::default();
            e.post_as(&handle, event, 0);
            handle
        });
        assert!(none.is_over() && !once.is_over() && !forever.is_over());
        left(&mut e, 1024);
        assert!(once.is_over() && !forever.is_over());
        e.stop(&once, 0);
        e.stop(&forever, 20);
        let out = left(&mut e, 1024);
        assert!((out[480] - 0.25).abs() < 0.02 && forever.is_over());
        // With no time to fade, and before its delay is over.
        let again = Handle::default();
        e.post_as(&again, 1, 0);
        e.stop(&again, 500);
        assert!(again.is_over());
    }

    #[test]
    fn media_are_normalised_as_the_nearest_with_a_setting_says() {
        use crate::hirc::Loudness;
        let gain = |own: Loudness, above: Loudness| {
            let mut objects = event(1, 0x403, 2, &[]);
            objects.push(sound(2, Node { loudness: own, ..node(3, &[]) }));
            objects.push((3, Object::Mixer(Node { loudness: above, ..Node::default() })));
            let mut e = engine(objects);
            e.post(1, 0);
            let media = e.take_requests()[0];
            let mut file = flat(&vec![VALUE; 10], RATE);
            let mut akd = b"akd \x04\0\0\0".to_vec();
            akd.extend(0.5f32.to_le_bytes());
            file.splice(12..12, akd);
            e.supply(media, Some(Media::whole(file)));
            left(&mut e, 512)[100]
        };
        let set = |own, normalised| Loudness { own, normalised };
        assert!((gain(set(false, true), set(false, false)) - 0.5).abs() < 0.01);
        assert!((gain(set(true, true), set(false, false)) - 0.25).abs() < 0.01);
        assert!((gain(set(false, false), set(false, true)) - 0.25).abs() < 0.01);
    }

    #[test]
    fn an_event_with_nothing_to_play_leaves_its_handle_empty() {
        let mut objects = event(1, 0x403, 2, &[]);
        objects.extend(event(3, 0x403, 40, &[]));
        objects.push(sound(2, Node::default()));
        let mut e = engine(objects);
        let empty = [1, 3, 77].map(|event| {
            let handle = Handle::default();
            e.post_as(&handle, event, 0);
            handle.is_empty()
        });
        assert_eq!(empty, [false, true, true]);
    }

    #[test]
    fn a_state_takes_its_time_to_change_a_bus() {
        let states = vec![StateGroup { group: 70, states: vec![(71, 60)] }];
        let mut objects = event(1, 0x403, 2, &[]);
        objects.push(sound(2, Node { bus: 9, ..node(0, &[(property::LOOP, 0)]) }));
        objects.push((9, Object::Bus(Node { states, ..Node::default() }, Ducking::default())));
        objects.push((60, Object::State(Properties(vec![(property::BUS_VOLUME, (-12.0412f32).to_bits())]))));
        let mut e = Engine::new(7);
        let times = StateTimes { default: 0, between: vec![(72, 71, 64)] };
        let settings = crate::bank::GlobalSettings { state_times: HashMap::from([(70, times)]), ..Default::default() };
        e.load(Bank { objects, settings: Some(settings), ..Bank::default() });
        e.post(1, 0);
        assert!((left(&mut e, 512)[500] - 0.5).abs() < 0.01);
        // At once, to within the block a volume slides over.
        e.set_state(70, 71);
        left(&mut e, 512);
        assert!((left(&mut e, 512)[500] - 0.125).abs() < 0.01);
        e.set_state(70, 72);
        left(&mut e, 512);
        assert!((left(&mut e, 512)[500] - 0.5).abs() < 0.01);
        // Over 64 ms, 3072 frames: half the decibels halfway.
        e.set_state(70, 71);
        let out = left(&mut e, 4096);
        assert!((out[2048] - 0.25).abs() < 0.03 && (out[4000] - 0.125).abs() < 0.01, "{} {}", out[2048], out[4000]);
    }

    /// Music switch 2 on state group 70: by default segment 3, which leaves its track (300 frames past its exit cue at
    /// 6000) at half the volume, at 71 segment 4, at 72 nothing that exists.
    fn music_switch(transition: Transition) -> Engine {
        let ms = |frames: f64| frames * 1000.0 / f64::from(RATE);
        let segment = |track| {
            let markers = vec![(1, 0.0), (2, ms(6000.0))];
            Object::Segment(Node::default(), vec![track], Segment { duration: ms(6000.0), markers })
        };
        let track = |parent, source: u32, volume: f32| {
            let clip = Clip { source, duration: ms(6300.0), ..Clip::default() };
            let source = Source { plugin: 0x2_0001, streaming: 1, id: source, file: source };
            let node = node(parent, &[(property::VOLUME, volume.to_bits())]);
            Object::Track(node, Track { sources: vec![source], clips: vec![clip] })
        };
        let tree = vec![(0, 3 << 16 | 1), (0, 3), (71, 4), (72, 99)];
        let switch = MusicSwitch { groups: vec![(70, true)], tree, transitions: vec![transition] };
        let mut objects = event(1, 0x403, 2, &[]);
        objects.push((2, Object::MusicSwitch(Node::default(), switch)));
        objects.extend([(3, segment(13)), (4, segment(14))]);
        objects.extend([(13, track(3, 100, -6.0206)), (14, track(4, 101, 0.0))]);
        engine(objects)
    }

    fn any_to_any(sync: u32, fade_out: u32, fade_in: u32) -> Transition {
        let any = vec![crate::hirc::ANY_OBJECT];
        Transition { from: any.clone(), to: any, fade_out, fade_in, sync }
    }

    #[test]
    fn music_changes_over_at_the_exit_cue() {
        let mut e = music_switch(any_to_any(SYNC_EXIT_CUE, 0, 0));
        let handle = Handle::default();
        e.post_as(&handle, 1, 0);
        left(&mut e, 1024);
        e.set_state(70, 71);
        left(&mut e, 512);
        let out = left(&mut e, 12_000);
        let at = |frame: usize| out[frame - 1536];
        assert!((at(5990) - 0.25).abs() < 0.01, "{}", at(5990));
        // The first rings on over the second's start.
        assert!((at(6010) - 0.75).abs() < 0.01, "{}", at(6010));
        assert!((at(6400) - 0.5).abs() < 0.01);
        assert!(handle.is_over());
    }

    #[test]
    fn music_stays_when_the_state_goes_back_in_time() {
        let mut e = music_switch(any_to_any(SYNC_EXIT_CUE, 0, 0));
        e.post(1, 0);
        left(&mut e, 512);
        for state in [71, 72, 0] {
            e.set_state(70, state);
            left(&mut e, 512);
        }
        let out = left(&mut e, 7000);
        assert_eq!(runs(&out), [6300 - 2048, -(7000 - 6300 + 2048)]);
        assert!((out[4000] - 0.25).abs() < 0.01);
    }

    #[test]
    fn music_goes_silent_and_on_where_no_state_leads() {
        let mut e = music_switch(any_to_any(0, 0, 0));
        e.set_state(70, 72);
        let handle = Handle::default();
        e.post_as(&handle, 1, 0);
        assert_eq!(runs(&left(&mut e, 2048)), [-2048]);
        assert!(!handle.is_over());
        for (state, level) in [(71, 0.5), (72, 0.0), (0, 0.25)] {
            e.set_state(70, state);
            left(&mut e, 512);
            assert!((left(&mut e, 1024)[1000] - level).abs() < 0.01);
        }
    }

    #[test]
    fn music_changes_over_at_once_with_fades() {
        let mut e = music_switch(any_to_any(0, 20, 40));
        e.post(1, 0);
        left(&mut e, 512);
        // It waits for the media it changes to, so that there is no gap.
        e.set_state(70, 71);
        assert!(left(&mut e, 512).iter().all(|v| (v - 0.25).abs() < 0.01));
        let out = left(&mut e, 4096);
        assert!((out[480] - 0.25).abs() < 0.02, "{}", out[480]);
        assert!((out[1440] - 0.375).abs() < 0.02 && (out[3000] - 0.5).abs() < 0.01);
    }

    #[test]
    fn media_stays_until_its_segment_starts() {
        // Nothing asks for the second segment's media but the wait for it.
        let minute = 60_000.0;
        let segment = |track| {
            let markers = vec![(1, 0.0), (2, minute)];
            Object::Segment(Node::default(), vec![track], Segment { duration: minute, markers })
        };
        let track = |parent, source: u32| {
            let clip = Clip { source, duration: 10.0, ..Clip::default() };
            let source = Source { plugin: 0x2_0001, streaming: 1, id: source, file: source };
            Object::Track(node(parent, &[]), Track { sources: vec![source], clips: vec![clip] })
        };
        let item = |segment, children| PlaylistItem { segment, children, loops: 1, ..PlaylistItem::default() };
        let mut objects = event(1, 0x403, 2, &[]);
        objects.push((2, Object::MusicPlaylist(Node::default(), vec![item(0, 2), item(3, 0), item(4, 0)])));
        objects.extend([(3, segment(13)), (4, segment(14)), (13, track(3, 8)), (14, track(4, 9))]);
        let mut e = engine(objects);
        e.post(1, 0);
        left(&mut e, 59 * RATE as usize);
        assert!(e.take_requests().is_empty());
        assert!(e.world.media.contains_key(&MediaRef { bank: 0, id: 9 }));
    }

    #[test]
    fn unused_media_is_dropped() {
        let mut objects = event(1, 0x403, 2, &[]);
        objects.push(sound(2, Node::default()));
        let mut e = engine(objects);
        e.post(1, 0);
        left(&mut e, 512);
        assert_eq!(e.world.media.len(), 1);
        left(&mut e, (KEEP_MEDIA + 2 * SWEEP_MEDIA) as usize);
        assert!(e.world.media.is_empty());
    }

    #[test]
    fn ranges_offset_what_starts() {
        let ranges = Ranges(vec![(property::VOLUME, (-6.0206f32).to_bits(), (-6.0206f32).to_bits())]);
        let mut objects = event(1, 0x403, 2, &[]);
        objects.push(sound(2, Node { ranges, ..Node::default() }));
        let mut e = engine(objects);
        e.post(1, 0);
        assert!((left(&mut e, 512)[60] - 0.25).abs() < 0.01);
    }
}
