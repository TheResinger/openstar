//! Posts events and mixes what they start into a stereo stream at [`RATE`].
//!
//! An event runs its actions. A play action walks down its target to the sounds to play; a sound's volume is the sum of
//! its own and that of every object above it, then of the buses it goes through, each moved by the game parameters.
//! Media is asked for ([`Engine::take_requests`]) and handed over ([`Engine::supply`]) by whoever runs the engine, so
//! nothing here waits on a file.
//!
//! Not done yet, each left out of the mix: effects, filters, bus ducking, voice limits and priorities, positions in the
//! world (everything plays as if at the listener), crossfades between a container's entries, and sounds a plug-in makes.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use crate::bank::Bank;
use crate::codebooks::Codebooks;
use crate::decoder::Media;
use crate::hirc::{property, Action, Curve, MusicSwitch, Node, Object, RanSeq, Source, TRANSITION_DELAY, TRANSITION_RATE};
use crate::music::{Cursor, Music, Playlist};
use crate::voice::{Block, Stretch, Voice};

pub use crate::voice::MediaRef;

/// Frames per second of the mix.
pub const RATE: u32 = 48_000;

/// Frames mixed at a time: what volumes follow parameters by.
const BLOCK: usize = 512;

/// Deepest tree of containers, and longest chain of parents and buses, followed.
const MAX_DEPTH: usize = 64;

/// Most play actions playing at once. Only a guard: the client's own limits are per object.
const MAX_PLAYING: usize = 256;

/// Entries in a row with nothing to hear before a container's list is given up.
const MAX_EMPTY: u32 = 16;

/// How long media nothing plays is kept, and how often that is looked at.
const KEEP_MEDIA: u64 = 30 * RATE as u64;
const SWEEP_MEDIA: u64 = 5 * RATE as u64;

/// How long a repeated event waits to start over, so that one which plays nothing does not run on every block.
const REPEAT_WAIT: u64 = RATE as u64;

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

/// All that what is playing reads: the objects, the game's parameters and states, and the media.
pub(crate) struct World {
    objects: HashMap<u32, Object>,
    /// The gain curves blend containers give their children: the parameter and the curve, by child.
    blends: HashMap<u32, Vec<(u32, Curve)>>,
    parameters: HashMap<u32, f32>,
    states: HashMap<u32, u32>,
    switches: HashMap<u32, u32>,
    muted: HashSet<u32>,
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
            states: HashMap::new(),
            switches: HashMap::new(),
            muted: HashSet::new(),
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

    fn parameter(&self, id: u32) -> f32 {
        self.parameters.get(&id).copied().unwrap_or(0.0)
    }

    /// An object's gain and pitch (in cents) with all that is above it.
    pub fn gain_and_pitch(&self, id: u32) -> (f32, f32) {
        let (mut decibels, mut gain, mut cents) = (0.0, 1.0, 0.0);
        for (id, node) in self.chain(id) {
            if self.muted.contains(&id) {
                return (0.0, 0.0);
            }
            let value = |id| node.properties.float(id).unwrap_or(0.0);
            decibels += value(property::VOLUME) + value(property::BUS_VOLUME);
            cents += value(property::PITCH);
            for curve in &node.curves {
                let y = curve.curve.at(self.parameter(curve.parameter));
                match u8::try_from(curve.property) {
                    Ok(property::VOLUME | property::BUS_VOLUME) if curve.curve.scaling == 2 => gain *= 1.0 + y,
                    Ok(property::VOLUME | property::BUS_VOLUME) => decibels += y,
                    Ok(property::PITCH) => cents += y,
                    _ => {}
                }
            }
            for (parameter, curve) in self.blends.get(&id).into_iter().flatten() {
                gain *= curve.at(self.parameter(*parameter));
            }
        }
        (gain.max(0.0) * 10f32.powf(decibels / 20.0), cents)
    }

    /// The gain and the cents a sound that starts is offset by, from the random ranges of it and those above it.
    pub fn random_offsets(&mut self, id: u32) -> (f32, f32) {
        let ranges = |property| -> Vec<(f32, f32)> {
            self.chain(id).filter_map(|(_, node)| node.ranges.float(property)).collect()
        };
        let (volumes, pitches) = (ranges(property::VOLUME), ranges(property::PITCH));
        let mut sum = |ranges: Vec<(f32, f32)>| ranges.into_iter().map(|(low, high)| self.random(low, high)).sum::<f32>();
        let (decibels, cents) = (sum(volumes), sum(pitches));
        (10f32.powf(decibels / 20.0), cents)
    }

    fn group_value(&self, state: bool, group: u32) -> Option<u32> {
        if state { &self.states } else { &self.switches }.get(&group).copied()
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

    /// Start an object, `None` when it plays nothing.
    fn start(&mut self, id: u32, depth: usize) -> Option<Play> {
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
                return Some(Play::Voice(Voice::new(self, id, media, Stretch::default(), loops)));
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
                let value = self.group_value(switch.state, switch.group).unwrap_or(switch.default);
                switch.values.iter().find(|v| v.0 == value)?.1.clone()
            }
            Object::Blend(_, children, _) => children.clone(),
            Object::Segment(..) => return Some(Play::Music(Box::new(Music::new(self, Cursor::Once(Some(id)))))),
            Object::MusicPlaylist(_, items) => {
                let playlist = Playlist::new(items.clone());
                return Some(Play::Music(Box::new(Music::new(self, Cursor::Playlist(playlist)))));
            }
            Object::MusicSwitch(_, switch) => {
                let child = self.music_switch(switch)?;
                return self.start(child, depth + 1);
            }
            Object::Action(_) | Object::Event(_) | Object::Mixer(_) | Object::Bus(_) | Object::Track(..) => return None,
        };
        let children: Vec<Play> = children.into_iter().filter_map(|c| self.start(c, depth + 1)).collect();
        (!children.is_empty()).then_some(Play::Together(children))
    }
}

/// Something playing.
enum Play {
    Voice(Voice),
    /// All at once, over when the last one is.
    Together(Vec<Play>),
    List(Box<List>),
    Music(Box<Music>),
}

impl Play {
    /// Add it to the block from frame `from` on. Returns the frame it ended at, if it did.
    fn run(&mut self, world: &mut World, block: &mut Block, from: usize) -> Option<usize> {
        match self {
            Play::Voice(voice) => voice.run(world, block, from),
            Play::Together(all) => run_all(all, world, block, from),
            Play::List(list) => list.run(world, block, from),
            Play::Music(music) => music.run(world, block, from),
        }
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
    object: u64,
    target: u32,
    delay: usize,
    paused: bool,
    /// The gain, and how much it changes each frame until it reaches 1 or, stopping, 0.
    gain: f32,
    slope: f32,
    play: Play,
}

/// An event's action waiting for its delay.
struct Pending {
    at: u64,
    object: u64,
    action: Action,
}

pub struct Engine {
    world: World,
    instances: Vec<Instance>,
    pending: Vec<Pending>,
    /// The event each object starts over once it plays nothing, and not before when.
    repeats: HashMap<u64, (u32, u64)>,
    swept: u64,
}

impl Engine {
    /// `seed` is what the random picks follow from.
    pub fn new(seed: u64) -> Engine {
        Engine {
            world: World::new(seed),
            instances: Vec::new(),
            pending: Vec::new(),
            repeats: HashMap::new(),
            swept: 0,
        }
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
        }
        for (id, object) in bank.objects {
            if let Object::Blend(_, _, layers) = &object {
                for layer in layers {
                    for (child, curve) in layer.children.iter().filter(|(_, curve)| !curve.points.is_empty()) {
                        self.world.blends.entry(*child).or_default().push((layer.parameter, curve.clone()));
                    }
                }
            }
            self.world.objects.insert(id, object);
        }
    }

    /// Run an event on a game object. False when there is no such event.
    pub fn post(&mut self, event: u32, object: u64) -> bool {
        let Some(Object::Event(actions)) = self.world.objects.get(&event) else {
            log::debug!("no event {event}");
            return false;
        };
        for id in actions.clone() {
            let Some(Object::Action(action)) = self.world.objects.get(&id) else { continue };
            let action = action.clone();
            let delay = action.properties.int(property::DELAY).unwrap_or(0);
            let (low, high) = int_range(&action);
            let offset = self.world.random(low as f32, high as f32);
            let delay = frames(f64::from(delay) + f64::from(offset));
            // A play action's delay is kept to the frame, the others' to the block.
            if action.kind >> 8 == 0x04 {
                self.play(&action, object, delay);
            } else if delay == 0 {
                self.run(&action, object);
            } else {
                self.pending.push(Pending { at: self.world.now + delay as u64, object, action });
            }
        }
        true
    }

    /// Post `event` on the object again each time nothing plays on it any more, or stop doing so.
    pub fn set_repeat(&mut self, object: u64, event: Option<u32>) {
        match event {
            Some(event) => self.repeats.insert(object, (event, self.world.now + REPEAT_WAIT)),
            None => self.repeats.remove(&object),
        };
    }

    /// Set a game parameter by its ID.
    pub fn set_parameter(&mut self, id: u32, value: f32) {
        self.world.parameters.insert(id, value);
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

    fn play(&mut self, action: &Action, object: u64, delay: usize) {
        if self.instances.len() >= MAX_PLAYING {
            log::debug!("too much playing to start {}", action.target);
            return;
        }
        let Some(play) = self.world.start(action.target, 0) else {
            log::debug!("{} plays nothing", action.target);
            return;
        };
        let fade = fade_frames(action);
        let (gain, slope) = if fade == 0 { (1.0, 0.0) } else { (0.0, 1.0 / fade as f32) };
        self.instances.push(Instance { object, target: action.target, delay, paused: false, gain, slope, play });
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
                        // One that is already stopping sooner goes on doing so.
                        i.slope = i.slope.min(-i.gain / fade as f32);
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
            0x12 => world.states.extend(action.value),
            0x19 => world.switches.extend(action.value),
            kind => log::debug!("action {kind:#x} on {} is not done yet", action.target),
        }
    }

    /// Mix the next frames into `out` (interleaved stereo).
    pub fn render(&mut self, out: &mut [f32]) {
        out.fill(0.0);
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
        let again: Vec<(u64, u32)> = (self.repeats.iter())
            .filter(|(object, (_, from))| now >= *from && !self.is_playing(**object))
            .map(|(object, (event, _))| (*object, *event))
            .collect();
        for (object, event) in again {
            self.post(event, object);
            self.set_repeat(object, Some(event));
        }

        let count = out.len() / 2;
        let world = &mut self.world;
        self.instances.retain_mut(|i| {
            if i.delay >= count {
                i.delay -= count;
                return true;
            }
            if i.paused {
                return true;
            }
            let from = std::mem::take(&mut i.delay);
            let end = (i.gain + i.slope * count as f32).clamp(0.0, 1.0);
            let mut block = Block { out: &mut *out, fade: (i.gain, end) };
            let over = i.play.run(world, &mut block, from).is_some();
            i.gain = end;
            let stopped = i.slope < 0.0 && end <= 0.0;
            if i.slope > 0.0 && end >= 1.0 {
                i.slope = 0.0;
            }
            !over && !stopped
        });
        for sample in out.iter_mut() {
            *sample = sample.clamp(-1.0, 1.0);
        }

        world.now += count as u64;
        if world.now - self.swept >= SWEEP_MEDIA {
            self.swept = world.now;
            let now = world.now;
            world.media.retain(|_, slot| !matches!(slot, Slot::Here(_, used) if now - *used > KEEP_MEDIA));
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
    use crate::hirc::{Clip, Layer, ParameterCurve, Properties, Ranges, Segment, Switch, Track};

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
        objects.push((9, Object::Bus(node(0, &[(property::BUS_VOLUME, (-6.0206f32).to_bits())]))));
        let mut e = engine(objects);
        assert!(e.post(1, 0) && !e.post(77, 0));
        // Nothing is heard, or lost, until the media is here.
        assert!(e.is_playing(0));
        let out = left(&mut e, 1000);
        assert_eq!(runs(&out), [128, -872]);
        assert!((out[64] - 0.5).abs() < 0.01, "{}", out[64]);
        assert!(!e.is_playing(0));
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
        objects.push((9, Object::Bus(Node { bus: 10, ..Node::default() })));
        objects.push((10, Object::Bus(bus)));
        let mut e = engine(objects);
        e.set_parameter(50, 1.0);
        e.post(1, 0);
        assert!((left(&mut e, 512)[500] - 0.5).abs() < 0.01);
        e.set_parameter(50, 0.5);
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
            [3, 5].map(|id| supply(&mut e, MediaRef { bank: 0, id }));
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

    use crate::hirc::PlaylistItem;

    #[test]
    fn repeats_until_told_not_to() {
        let mut objects = event(1, 0x403, 2, &[]);
        objects.push(sound(2, Node::default()));
        let mut e = engine(objects);
        e.post(1, 0);
        e.set_repeat(0, Some(1));
        let second = RATE as usize;
        assert_eq!(runs(&left(&mut e, second * 2)).iter().filter(|r| **r == 128).count(), 2);
        e.set_repeat(0, None);
        assert!(runs(&left(&mut e, second * 2)).len() <= 2);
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
