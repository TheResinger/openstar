//! The sequences spells play over a figure's locomotion (`spec/rules/spell-animation.md` §3–4).
//!
//! A unit has two action channels, its own (4) and the one others' spells use (5), above the legs' (0). Each effect
//! on them plays its birth once, its loop until it ends, then its death (`FUN_14071a6e0`). Every sequence playing has
//! a bone priority class, and each bone follows the one that holds it most strongly (`FUN_1402f02e0`): the upper
//! body casts while the legs keep running.
//!
//! The channels of the hands (2 and 3) and of the sheathing sequences (6) are here too, played by the unit's weapon
//! ([`sheath`]).

use super::sheath::{Weapon, WeaponUse};
use super::*;
use openstar_lua::openstar_rules::spell_visual::{action_class, locomotion_class, BonePriorities, LEGS_CLASSES};

/// How long a channel takes to fade out when nothing is left on it (`FUN_14046c8e0`, sequence 0).
const CLEAR_BLEND_MS: f32 = 150.0;

/// `ModelSequence.flag`: the sequence leaves the weapon sheathed, and with 8 as well it is put away at once
/// (`FUN_140470b80` / `FUN_140471230`, called with `~flag & 1` and `flag & 8`).
const FLAG_SHEATHED: u32 = 0x1;
const FLAG_SHEATHE_NOW: u32 = 0x8;

/// A spell effect to play on a unit, its sequences already picked for the unit's weapon.
#[derive(Debug, Clone, PartialEq)]
pub struct ActionPlay {
    pub unit: u32,
    /// The cast it belongs to, which [`ActionCommand::Stop`] names.
    pub cast: u32,
    /// The birth, the loop and the death, each the sequence asked for then its `FallBackID`s; empty for none.
    pub sequences: [Vec<u16>; 3],
    pub delay_ms: f32,
    /// Waits for a model event of the caster's own sequence as well.
    pub event: Option<EventDelay>,
    /// `None`: until the cast stops it.
    pub duration_ms: Option<f32>,
    /// Plays its birth fast enough to fit in this long.
    pub fit_ms: Option<f32>,
    pub own_channel: bool,
    /// Plays whatever the channel holds (another unit's own channel, `FUN_14071a6e0`).
    pub force: bool,
    pub priority: u32,
    /// Picks among a sequence's variants, the same for the whole cast.
    pub seed: u16,
    /// `ModelSequence.flag` of those of `sequences` that have any.
    pub flags: Vec<(u16, u32)>,
}

/// The time of `event` in the first of `sequences` the model of `unit` carries.
#[derive(Debug, Clone, PartialEq)]
pub struct EventDelay {
    pub unit: u32,
    pub event: u32,
    pub sequences: Vec<u16>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ActionCommand {
    Play(ActionPlay),
    /// End what cast plays until it is stopped: on to its death, after the birth if that still plays.
    Stop { cast: u32 },
    /// End all it plays, what has a duration of its own too.
    End { cast: u32 },
    /// Drop all it plays, with no death.
    Cut { cast: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Waiting,
    Birth,
    Loop,
    Death,
}

/// A sequence of an action on the model: its window, blend time and bone priority class.
#[derive(Debug, Clone, Copy)]
pub(super) struct ActionClip {
    pub(super) animation: openstar_vfs::m3::Animation,
    pub(super) class: u32,
    /// Its `ModelSequence.flag`.
    pub(super) flags: u32,
}

#[derive(Debug, Clone)]
struct Action {
    id: u32,
    cast: u32,
    channel: usize,
    priority: u32,
    force: bool,
    clips: [Option<ActionClip>; 3],
    starts_at: f32,
    persistent: bool,
    /// Whether the loop plays, and when it ends by itself.
    loops: bool,
    loop_until: f32,
    birth_speed: f32,
    speed: f32,
    phase: Phase,
    since: f32,
    stopped: bool,
}

impl Action {
    fn over(&self, now_ms: f32) -> bool {
        self.stopped || now_ms >= self.loop_until
    }

    fn speed_of(&self, phase: Phase) -> f32 {
        match phase {
            Phase::Birth => self.birth_speed,
            Phase::Death => self.speed,
            _ => 1.0,
        }
    }

    fn clip(&self, phase: Phase) -> Option<ActionClip> {
        match phase {
            Phase::Waiting => None,
            Phase::Birth => self.clips[0],
            Phase::Loop => self.clips[1],
            Phase::Death => self.clips[2],
        }
    }

    /// Whether the phase's one-shot has played through.
    fn played(&self, now_ms: f32) -> bool {
        self.clip(self.phase).is_none_or(|c| now_ms >= self.since + length(&c.animation) / self.speed_of(self.phase))
    }
}

fn length(a: &openstar_vfs::m3::Animation) -> f32 {
    a.end_ms.saturating_sub(a.start_ms) as f32
}

/// One sequence fading in on a channel, or the channel fading out (`None`).
#[derive(Debug, Clone, Copy)]
struct ActionLayer {
    clip: Option<(Clip, u32)>,
    priority: u32,
    since: f32,
    blend_ms: f32,
}

impl ActionLayer {
    fn weight(&self, now_ms: f32) -> f32 {
        if self.blend_ms <= 0.0 { 1.0 } else { ((now_ms - self.since) / self.blend_ms).clamp(0.0, 1.0) }
    }
}

/// The channels after the two of the actions: each hand's pose, left then right (the client's 2 and 3), and the
/// sequences that draw and sheathe the weapon (6).
const HAND_CHANNELS: [usize; 2] = [2, 3];
const SHEATH_CHANNEL: usize = 4;
/// The feet stepping round under a turned body (the client's 7), and its bone priority class (`FUN_14046cdc0`): over
/// the stand, under the actions.
const SHUFFLE_CHANNEL: usize = 5;
const SHUFFLE_CLASS: u32 = 14;
const CHANNELS: usize = 6;

#[derive(Debug, Clone, Default)]
struct Channel {
    layers: Vec<ActionLayer>,
    /// The action whose sequence is on it.
    owner: Option<u32>,
}

impl Channel {
    /// Fade `clip` in, or the channel out (`None`), unless that is what it shows.
    fn show(&mut self, clip: Option<ActionClip>, now_ms: f32) {
        let top = self.layers.last().and_then(|l| l.clip.as_ref()).map(|(c, class)| (c.id, *class));
        if top == clip.map(|c| (c.animation.sequence_id, c.class)) {
            return;
        }
        self.push(clip, now_ms);
    }

    fn push(&mut self, clip: Option<ActionClip>, now_ms: f32) {
        self.layers.push(ActionLayer {
            clip: clip.map(|c| (Clip::new(&c.animation, now_ms, c.animation.loops()), c.class)),
            priority: 0,
            since: now_ms,
            blend_ms: clip.map_or(CLEAR_BLEND_MS, |c| c.animation.blend_ms as f32),
        });
        if self.layers.len() > MAX_LAYERS {
            self.layers.remove(0);
        }
    }
}

/// A figure's action channels and the effects waiting for or playing on them.
#[derive(Debug, Clone, Default)]
pub(super) struct Actions {
    channels: [Channel; CHANNELS],
    list: Vec<Action>,
    next_id: u32,
    /// How many sequences the unit's own channel has played, for [`Stance::plays`].
    pub(super) own_plays: u32,
    pub(super) weapon: Weapon,
}

impl Actions {
    /// [`Animator::plays`] of the channels.
    pub(super) fn plays(&self) -> impl Iterator<Item = (Clip, f32, f32)> + '_ {
        self.channels.iter().flat_map(|c| {
            let until = c.layers.iter().skip(1).map(|l| l.since).chain([f32::INFINITY]);
            c.layers.iter().zip(until).filter_map(|(l, until)| Some((l.clip?.0, l.since, until)))
        })
    }

    fn showing(&self) -> bool {
        self.channels.iter().any(|c| !c.layers.is_empty())
    }

    /// Whether an action holds the unit ready to fight, or did until just now ([`Weapon::ready`]).
    pub(super) fn ready(&self, now_ms: f32) -> bool {
        self.weapon.ready(now_ms)
    }

    /// The unit's state is `state`, for its weapon.
    pub(super) fn tell_weapon(&mut self, state: &WeaponUse, now_ms: f32) {
        let plays = self.weapon.tell(state, now_ms);
        self.show_weapon(plays, now_ms);
    }

    /// Play `plays`, which draws or sheathes the weapon, and pose the hands for where its models are. A sequence
    /// that plays already starts over (the play's flag 2).
    fn show_weapon(&mut self, plays: Option<ActionClip>, now_ms: f32) {
        if plays.is_some() {
            self.channels[SHEATH_CHANNEL].push(plays, now_ms);
        }
        for (channel, hand) in HAND_CHANNELS.into_iter().zip(self.weapon.hands()) {
            self.channels[channel].show(hand, now_ms);
        }
    }

    /// For the unit in another figure: its weapon's state, and what it is playing when that is the `same_body` in
    /// other gear, which the client changes on the model as it plays. On another body what it was playing ends, and with
    /// it the hold.
    pub(super) fn refigured(&self, same_body: bool, now_ms: f32) -> Actions {
        let mut weapon = self.weapon.refit();
        if same_body {
            let mut channels = self.channels.clone();
            // The weapon's are shown again once it is fitted.
            HAND_CHANNELS.into_iter().chain([SHEATH_CHANNEL]).for_each(|c| channels[c] = Channel::default());
            return Actions { weapon, channels, list: self.list.clone(), ..*self };
        }
        for (i, channel) in self.channels.iter().enumerate().take(sheath::CHANNELS.len()) {
            if channel.owner.is_some() {
                weapon.empty(i, now_ms);
            }
        }
        Actions { weapon, own_plays: self.own_plays, ..Actions::default() }
    }

    /// Ends what `cast` plays until it is stopped. One still waiting for its time never plays.
    pub(super) fn stop(&mut self, cast: u32) {
        self.list.retain(|a| !(a.persistent && a.cast == cast && a.phase == Phase::Waiting));
        for a in self.list.iter_mut().filter(|a| a.persistent && a.cast == cast) {
            a.stopped = true;
        }
    }

    /// Ends all `cast` plays. One still waiting for its time never plays.
    pub(super) fn end_all(&mut self, cast: u32) {
        self.list.retain(|a| !(a.cast == cast && a.phase == Phase::Waiting));
        for a in self.list.iter_mut().filter(|a| a.cast == cast) {
            a.stopped = true;
        }
    }

    /// Whether `action` may take its channel: not from a stronger one.
    fn admits(&self, action: &Action) -> bool {
        let owner = self.channels[action.channel].owner.filter(|&o| o != action.id);
        let held = owner.and_then(|o| self.list.iter().find(|a| a.id == o)).map(|a| a.priority);
        action.force || held.is_none_or(|p| p <= action.priority)
    }

    fn index(&self, id: u32) -> Option<usize> {
        self.list.iter().position(|a| a.id == id)
    }

    /// Put action `id` in `phase` and play its sequence. One that may not take the channel waits for it if it
    /// loops, and ends otherwise.
    fn enter(&mut self, id: u32, phase: Phase, now_ms: f32) {
        let Some(i) = self.index(id) else { return };
        self.list[i].phase = phase;
        self.list[i].since = now_ms;
        let action = self.list[i].clone();
        let Some(clip) = action.clip(phase) else { return };
        if !self.admits(&action) {
            if !action.loops || phase == Phase::Death {
                self.list.remove(i);
            }
            return;
        }
        let speed = action.speed_of(phase);
        let mut c = Clip::new(&clip.animation, now_ms, phase == Phase::Loop);
        c.speed = speed;
        self.own_plays += u32::from(action.channel == 0);
        let channel = &mut self.channels[action.channel];
        channel.owner = Some(id);
        channel.layers.push(ActionLayer {
            clip: Some((c, clip.class)),
            priority: action.priority,
            since: now_ms,
            // `FUN_1402f80c0` shortens the blend with the speed.
            blend_ms: clip.animation.blend_ms as f32 / speed.max(1.0),
        });
        if channel.layers.len() > MAX_LAYERS {
            channel.layers.remove(0);
        }
        let (draws, now) = (clip.flags & FLAG_SHEATHED == 0, clip.flags & FLAG_SHEATHE_NOW != 0);
        let plays = self.weapon.action(action.channel, draws, now, now_ms);
        self.show_weapon(plays, now_ms);
    }

    /// After its birth or its loop: on to the next phase, or done.
    fn next(&mut self, id: u32, now_ms: f32) {
        let Some(a) = self.index(id).map(|i| &self.list[i]) else { return };
        let owns = self.channels[a.channel].owner == Some(id);
        if a.phase != Phase::Loop && a.phase != Phase::Death && a.loops && !a.over(now_ms) {
            self.enter(id, Phase::Loop, now_ms);
        } else if a.phase != Phase::Death && a.clips[2].is_some() && (owns || a.phase == Phase::Waiting) {
            self.enter(id, Phase::Death, now_ms);
        } else {
            self.end(id, now_ms);
        }
    }

    /// Drop all `cast` plays.
    pub(super) fn cut(&mut self, cast: u32, now_ms: f32) {
        for id in self.list.iter().filter(|a| a.cast == cast).map(|a| a.id).collect::<Vec<_>>() {
            self.end(id, now_ms);
        }
    }

    /// Drop action `id`, giving its channel back to the strongest one under it (`FUN_14071ab20`), else fading it
    /// out.
    fn end(&mut self, id: u32, now_ms: f32) {
        let Some(i) = self.index(id) else { return };
        let channel = self.list.remove(i).channel;
        if self.channels[channel].owner != Some(id) {
            return;
        }
        self.channels[channel].owner = None;
        let under = self
            .list
            .iter()
            .filter(|a| a.channel == channel && a.phase == Phase::Loop && !a.over(now_ms))
            .max_by_key(|a| (a.priority, a.id))
            .map(|a| a.id);
        match under {
            Some(under) => self.enter(under, Phase::Loop, now_ms),
            None => {
                self.weapon.empty(channel, now_ms);
                self.channels[channel].push(None, now_ms);
            }
        }
    }

    pub(super) fn advance(&mut self, now_ms: f32) {
        for id in self.list.iter().map(|a| a.id).collect::<Vec<_>>() {
            let Some(a) = self.index(id).map(|i| &self.list[i]) else { continue };
            match a.phase {
                Phase::Waiting if now_ms >= a.starts_at => {
                    if a.clips[0].is_some() {
                        self.enter(id, Phase::Birth, now_ms);
                    } else {
                        self.next(id, now_ms);
                    }
                }
                Phase::Birth if a.played(now_ms) => self.next(id, now_ms),
                Phase::Loop if a.over(now_ms) => self.next(id, now_ms),
                Phase::Death if a.played(now_ms) => self.next(id, now_ms),
                _ => {}
            }
        }
        let plays = self.weapon.advance(now_ms);
        self.show_weapon(plays, now_ms);
        // **PROVISIONAL**: a sheathing sequence played through is taken off as the actions' are; what the client's
        // sequence-end callback does for channel 6 was not read.
        let sheathing = &mut self.channels[SHEATH_CHANNEL];
        if sheathing.layers.last().is_some_and(|l| l.clip.as_ref().is_some_and(|(c, _)| c.finished(now_ms))) {
            sheathing.push(None, now_ms);
        }
        for c in &mut self.channels {
            // What a fully faded in layer covers is gone; a channel faded out is empty.
            if let Some(i) = c.layers.iter().rposition(|l| l.weight(now_ms) >= 1.0) {
                c.layers.drain(..i);
            }
            if c.layers.first().is_some_and(|l| l.clip.is_none()) && c.layers.len() == 1 && c.layers[0].weight(now_ms) >= 1.0 {
                c.layers.clear();
            }
        }
    }
}

/// One sequence's part in the pose.
struct Part<'a> {
    channel: usize,
    share: f32,
    /// By bone; `None` before any action played, when nothing needs them.
    priorities: Option<&'a Vec<i32>>,
    play: u32,
    /// Its sequence's M3 flags.
    flags: u16,
    pose: Vec<LocalTransform>,
}

/// How many sequences may move one bone (`FUN_1402f02e0` keeps four).
const MAX_ON_BONE: usize = 4;
/// Less than this of a bone is nothing (`0x140b79cc4`, `0x140c41f64`).
const NO_SHARE: f32 = 1e-5;

/// A sequence on one bone.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct OnBone {
    /// Its index among the parts.
    part: usize,
    /// Its class's priority on the bone, then the play's own.
    rank: (i32, u32),
    /// Its share of its channel, and in the end of the bone.
    share: f32,
    /// What it takes of what the stronger ones leave it.
    takes: f32,
}

/// The sequences on one bone, the strongest first.
#[derive(Debug, Clone, Copy, Default)]
struct BoneList {
    on: [OnBone; MAX_ON_BONE],
    len: usize,
}

impl BoneList {
    /// Put `s` after those of a higher rank, or of its rank with as much of a share. A fifth drops off.
    fn insert(&mut self, s: OnBone) {
        let under = |o: &OnBone| s.rank > o.rank || (s.rank == o.rank && s.share > o.share);
        let at = self.on[..self.len].iter().position(under).unwrap_or(self.len);
        if at < MAX_ON_BONE {
            self.len = (self.len + 1).min(MAX_ON_BONE);
            self.on.copy_within(at..self.len - 1, at + 1);
            self.on[at] = s;
        }
    }

    /// Work out what each takes of what the ones before it leave, dropping those that are left nothing.
    fn take_turns(&mut self) {
        let mut left = 1.0;
        for i in 0..self.len {
            self.on[i].takes = self.on[i].share / left;
            left -= self.on[i].share;
            if left < NO_SHARE {
                self.len = i + 1;
                break;
            }
        }
    }
}

/// The sequences that move one bone, strongest first, each with its share of the bone and what it takes of the pose
/// the weaker ones make (`FUN_1402f02e0`). `parts` are each one's channel, rank and share of the channel, channel by
/// channel.
///
/// On its channel each sequence takes its share of what the stronger ones there leave, so the last of a channel that
/// is full takes all that is left: a run fading in over a stand, which holds every bone less strongly, leaves nothing
/// to what is under both. Then the ones of a rank, whatever their channels, cover as much as the one of them that takes
/// the most, in proportion to their shares.
fn on_bone(parts: impl Iterator<Item = (usize, (i32, u32), f32)>) -> BoneList {
    let mut parts = parts.enumerate().peekable();
    let mut all = BoneList::default();
    while let Some(&(_, (channel, ..))) = parts.peek() {
        let mut own = BoneList::default();
        while let Some((part, (_, rank, share))) = parts.next_if(|p| p.1 .0 == channel) {
            own.insert(OnBone { part, rank, share, takes: 0.0 });
        }
        own.take_turns();
        own.on[..own.len].iter().for_each(|&s| all.insert(s));
    }
    let mut left = 1.0;
    let len = all.len;
    for run in all.on[..len].chunk_by_mut(|a, b| a.rank == b.rank) {
        let cover = run.iter().map(|s| s.takes).fold(0.0, f32::max);
        let sum: f32 = run.iter().map(|s| s.share).sum();
        if sum >= NO_SHARE {
            run.iter_mut().for_each(|s| s.share *= cover * left / sum);
            left *= 1.0 - cover;
        }
    }
    all.take_turns();
    // The weakest makes up what is missing.
    if let Some(last) = all.on[..all.len].last_mut() {
        last.takes = 1.0;
    }
    all
}

/// Each bone's transform from the sequences playing: from the weakest up, each stronger one blended in by what it
/// takes (`FUN_140307280`). With each, how much of the bone the sequences that keep the look poses off hold
/// ([`KEEPS_LOOK_OFF`]).
fn mix(parts: &[Part], bones: usize) -> (Vec<LocalTransform>, Vec<f32>) {
    (0..bones)
        .map(|bone| {
            let rank = |p: &Part| (p.priorities.and_then(|v| v.get(bone)).copied().unwrap_or(0), p.play);
            let list = on_bone(parts.iter().map(|p| (p.channel, rank(p), p.share)));
            let on = &list.on[..list.len];
            let held_off: f32 = on.iter().filter(|s| parts[s.part].flags & KEEPS_LOOK_OFF != 0).map(|s| s.share).sum();
            let pose = |s: &OnBone| parts[s.part].pose[bone];
            let mixed = on.iter().rev().map(|s| (pose(s), s.takes)).reduce(|(under, _), (over, takes)| {
                (blend_transform(&under, &over, takes), takes)
            });
            (mixed.map_or(parts[0].pose[bone], |m| m.0), held_off)
        })
        .unzip()
}

/// Which of the `variants` of a sequence `seed` picks, each as likely as its weight, or as any other when they have none
/// (`FUN_1402f6c40`).
pub(crate) fn pick_variant<'a, I: Iterator<Item = &'a openstar_vfs::m3::Animation>>(
    variants: impl Fn() -> I,
    seed: u16,
) -> Option<&'a openstar_vfs::m3::Animation> {
    let total: u32 = variants().map(|a| a.weight as u32).sum();
    if total == 0 {
        return variants().nth((variants().count() * seed as usize) >> 16);
    }
    let mut pick = ((total as u64 * seed as u64) >> 16) as u32;
    for a in variants() {
        if pick < a.weight as u32 {
            return Some(a);
        }
        pick -= a.weight as u32;
    }
    variants().next()
}

impl Animator {
    /// The variant of sequence `id` that `seed` picks, each as likely as its weight (`FUN_1402f6c40`).
    pub(super) fn variant(&self, id: u16, seed: u16) -> Option<&openstar_vfs::m3::Animation> {
        pick_variant(|| self.sequences.iter().filter(move |a| a.sequence_id == id && a.end_ms > a.start_ms), seed)
    }

    /// Work out how strongly `classes` hold each bone, the ones not known yet.
    pub(super) fn prioritise(&mut self, classes: impl IntoIterator<Item = u32>, table: &BonePriorities) {
        for class in classes {
            let bones = &self.bones;
            self.priorities.entry(class).or_insert_with(|| {
                table.for_skeleton(class, bones.iter().map(|b| (if b.id == u16::MAX { 0 } else { b.id as u32 }, b.parent)))
            });
        }
    }

    /// When `event` happens in the first of `ids` the model carries, in ms from that sequence's start.
    pub(super) fn event_time(&self, ids: &[u16], event: u32, seed: u16) -> Option<f32> {
        let a = ids.iter().find_map(|&id| self.variant(id, seed))?;
        let at = self.events.iter().find(|e| e.event == event && (a.start_ms..=a.end_ms).contains(&e.time_ms))?;
        Some((at.time_ms - a.start_ms) as f32)
    }

    /// Queue `play` to start `event_ms` after its own delay. Dropped when the model lacks one of its sequences
    /// (`FUN_14071acb0`).
    pub(super) fn start_action(&mut self, play: &ActionPlay, event_ms: f32, now_ms: f32, table: &BonePriorities) {
        let mut clips = [None; 3];
        for (clip, ids) in clips.iter_mut().zip(&play.sequences) {
            let Some(&asked) = ids.first() else { continue };
            let found = ids.iter().find_map(|&id| self.variant(id, play.seed)).copied();
            // `FUN_1402f6c40`: a fallback that ends at standing does not play.
            let Some(animation) = found.filter(|a| a.sequence_id != 150) else {
                log::debug!("unit {}: no sequence {asked} to play", play.unit);
                return;
            };
            let flags = play.flags.iter().find(|f| f.0 == animation.sequence_id).map_or(0, |f| f.1);
            let class = action_class(animation.region, animation.sequence_id == asked);
            *clip = Some(ActionClip { animation, class, flags });
        }
        if clips.iter().all(Option::is_none) {
            return;
        }
        self.prioritise(LEGS_CLASSES.into_iter().chain(clips.iter().flatten().map(|c| c.class)), table);
        let starts_at = now_ms + play.delay_ms + event_ms;
        let loops = clips[1].is_some() && play.duration_ms != Some(0.0);
        let (mut speed, mut loop_until) = (1.0, f32::INFINITY);
        if let (true, Some(duration)) = (loops, play.duration_ms) {
            // The birth and the death share the time, faster if it is too short for both.
            let of = |c: &Option<ActionClip>| c.map_or(0.0, |c| length(&c.animation));
            let (birth, death) = (of(&clips[0]), of(&clips[2]));
            speed = ((birth + death) / duration).max(1.0);
            loop_until = starts_at + duration - death / speed;
        }
        let birth = clips[0].map_or(0.0, |c| length(&c.animation));
        let fit = play.fit_ms.filter(|&fit| fit > 0.0).map_or(1.0, |fit| (birth / fit).max(1.0));
        let id = self.actions.next_id;
        self.actions.next_id += 1;
        log::debug!(
            "unit {}: cast {} plays {:?} in {} ms on channel {}",
            play.unit, play.cast,
            clips.map(|c| c.map_or(0, |c| c.animation.sequence_id)),
            starts_at - now_ms,
            if play.own_channel { 4 } else { 5 },
        );
        self.actions.list.push(Action {
            id,
            cast: play.cast,
            channel: if play.own_channel { 0 } else { 1 },
            priority: play.priority,
            force: play.force,
            clips,
            starts_at,
            persistent: play.duration_ms.is_none(),
            loops,
            loop_until,
            birth_speed: speed * fit,
            speed,
            phase: Phase::Waiting,
            since: now_ms,
            stopped: false,
        });
    }

    /// Step the feet round to the right (`Some(true)`) or the left while the model has the sequence, or stop.
    pub(super) fn shuffle(&mut self, right: Option<bool>, now_ms: f32, table: Option<&BonePriorities>) {
        let id = right.map(|right| if right { SEQ_SHUFFLE_RIGHT } else { SEQ_SHUFFLE_LEFT });
        let clip = id.and_then(|id| self.variant(id, 0)).map(|&animation| {
            ActionClip { animation, class: SHUFFLE_CLASS, flags: 0 }
        });
        if let (Some(_), Some(table)) = (clip, table) {
            self.prioritise(LEGS_CLASSES.into_iter().chain([SHUFFLE_CLASS]), table);
        }
        if clip.is_some() || !self.actions.channels[SHUFFLE_CHANNEL].layers.is_empty() {
            self.actions.channels[SHUFFLE_CHANNEL].show(clip, now_ms);
        }
    }

    /// The local pose with the action channels over the legs' and the poses over both, or `None` when they are empty.
    pub(super) fn mixed_pose(&self, now_ms: f32) -> Option<Vec<LocalTransform>> {
        if !self.actions.showing() {
            return None;
        }
        let part = |channel, share, clip: &Clip, class, play| {
            let priorities = self.priorities.get(&class);
            // A hand's pose holds the fingers alone (priority 0 elsewhere, under any legs'): only they are read.
            let hand = channel > 0 && HAND_CHANNELS.contains(&(channel - 1));
            let wanted = |bone: usize| !hand || priorities.is_none_or(|p| p[bone] != 0);
            let pose = local_pose_of(&self.bones, Some(clip.track_time(now_ms)), wanted);
            Part { channel, share, priorities, play, flags: clip.flags, pose }
        };
        let mut parts = Vec::new();
        for (layer, share) in self.layers.iter().zip(self.shares(now_ms)) {
            if share > 0.0 {
                parts.push(part(0, share, &layer.clip, layer.clip.class.unwrap_or_else(|| locomotion_class(layer.clip.id)), 0));
            }
        }
        for (i, channel) in self.actions.channels.iter().enumerate() {
            let mut left = 1.0;
            for layer in channel.layers.iter().rev() {
                let w = layer.weight(now_ms);
                if let (Some((clip, class)), true) = (&layer.clip, w * left > 0.0) {
                    parts.push(part(i + 1, w * left, clip, *class, layer.priority + 1));
                }
                left *= 1.0 - w;
            }
        }
        let (mut locals, held_off) = mix(&parts, self.bones.len());
        self.lay_poses(&mut locals, |bone| held_off[bone], now_ms);
        Some(locals)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_vfs::m3::{Animation, ModelEvent};

    const BIRTH: u16 = 100;
    const LOOP: u16 = 101;
    const DEATH: u16 = 102;
    const SWING: u16 = 110;

    /// A hip, the spine over it and a leg. Standing they are at x 0, running at 10, and in the actions at 20
    /// (birth), 30 (loop), 40 (death) and 50 (swing).
    fn figure() -> Animator {
        let keys = [(0, 0.0), (1000, 0.0), (1001, 10.0), (2000, 10.0), (2001, 20.0), (2500, 20.0), (2501, 30.0),
            (3000, 30.0), (3001, 40.0), (3200, 40.0), (3201, 50.0), (3600, 50.0)];
        let bone = |id, parent| Bone {
            id, parent, name_hash: 0, flags: 0, render_state: 0, scale: Vec::new(), scale_divisor: Vec::new(),
            translation: keys.map(|(t, x)| (t, [x, 0.0, 0.0])).to_vec(),
            rotation: Vec::new(),
            bind: Mat4::IDENTITY.to_cols_array(),
            inverse_bind: Mat4::IDENTITY.to_cols_array(),
            bind_position: [0.0; 3],
        };
        let seq = |sequence_id, flags, region, start_ms, end_ms| Animation {
            sequence_id, flags, region, weight: 100, blend_ms: 0, start_ms, end_ms, ..Default::default()
        };
        let sequences = vec![
            seq(150, 1, 0, 0, 1000),
            seq(152, 1, 0, 1001, 2000),
            seq(BIRTH, 0, 1, 2001, 2500),
            seq(LOOP, 1, 1, 2501, 3000),
            seq(DEATH, 0, 1, 3001, 3200),
            seq(SWING, 0, 0, 3201, 3600),
        ];
        Animator {
            bones: vec![bone(128, None), bone(1, Some(0)), bone(5, Some(0))].into(),
            rest_inverse: vec![Mat4::IDENTITY; 3],
            bind: vec![Mat4::IDENTITY; 3],
            layers: vec![Layer { clip: Clip::new(&sequences[0], 0.0, true), since: 0.0, blend_ms: 0.0 }],
            sequences,
            queued: None,
            legs_class: None,
            poses: Default::default(),
            body_type: None,
            pose_layers: Default::default(),
            shuffles: None,
            extent: [1.0, 1.5],
            events: vec![ModelEvent { time_ms: 3301, event: 2 }],
            sounds: Default::default(),
            priorities: HashMap::new(),
            actions: Actions::default(),
            full_matrices: false,
            points: HashMap::new(),
            billboards: HashMap::new(),
            held: HashMap::new(),
            held_states: HashMap::new(),
            objects: HashMap::new(),
            spawn: None,
            render_states: Vec::new().into(),
            point_states: HashMap::new(),
        }
    }

    /// The shipped rows of `ModelBonePriority.tbl` for the classes played here.
    fn table() -> BonePriorities {
        BonePriorities::from_rows([(1, 0, 10), (2, 0, 30), (3, 0, 20), (3, 1, 40), (4, 0, 100), (9, 0, 40)])
    }

    fn play(cast: u32, sequences: [u16; 3], duration_ms: Option<f32>, priority: u32) -> ActionPlay {
        ActionPlay {
            unit: 1, cast, sequences: sequences.map(|s| if s == 0 { Vec::new() } else { vec![s] }),
            delay_ms: 0.0, event: None, duration_ms, fit_ms: None, own_channel: true, force: false, priority, seed: 0,
            flags: Vec::new(),
        }
    }

    /// The bones' own x at `now_ms`.
    fn at(a: &mut Animator, now_ms: f32) -> [f32; 3] {
        a.advance(now_ms);
        let pose = a.mixed_pose(now_ms).unwrap_or_else(|| local_pose(&a.bones, Some(a.current().track_time(now_ms))));
        [0, 1, 2].map(|i| (pose[i].translation.x * 100.0).round() / 100.0)
    }

    #[test]
    fn a_cast_loops_until_it_is_stopped() {
        let mut a = figure();
        a.start_action(&play(5, [BIRTH, LOOP, DEATH], None, 1), 0.0, 0.0, &table());
        // Standing, the upper body action holds every bone.
        assert_eq!(at(&mut a, 0.0), [20.0; 3]);
        assert_eq!(at(&mut a, 600.0), [30.0; 3]);
        assert_eq!(at(&mut a, 5000.0), [30.0; 3]);
        a.actions.stop(6);
        assert_eq!(at(&mut a, 5010.0), [30.0; 3]);
        a.actions.stop(5);
        assert_eq!(at(&mut a, 5020.0), [40.0; 3]);
        // The death (199 ms) over, the channel fades out over 150 ms.
        at(&mut a, 5230.0);
        let x = at(&mut a, 5305.0)[0];
        assert!((19.0..21.0).contains(&x), "{x}");
        assert_eq!(at(&mut a, 5400.0), [0.0; 3]);
        assert!(a.actions.list.is_empty() && !a.actions.showing());
    }

    #[test]
    fn an_action_holds_the_unit_ready_until_two_seconds_after_it() {
        let mut a = figure();
        assert!(!a.actions.ready(0.0));
        a.start_action(&play(5, [BIRTH, LOOP, DEATH], None, 1), 0.0, 0.0, &table());
        at(&mut a, 0.0);
        at(&mut a, 600.0);
        a.actions.stop(5);
        at(&mut a, 5000.0);
        // The death ends at 5199.
        at(&mut a, 5200.0);
        assert!(a.actions.ready(7199.0));
        assert!(!a.actions.ready(7200.0));
        // Another action before then holds on, and the time starts over at its end.
        a.start_action(&play(6, [SWING, 0, 0], Some(0.0), 1), 0.0, 7000.0, &table());
        at(&mut a, 7000.0);
        assert!(a.actions.ready(7300.0));
        at(&mut a, 7400.0);
        assert!(a.actions.ready(9399.0) && !a.actions.ready(9400.0));
    }

    #[test]
    fn a_sheathed_sequence_does_not_draw() {
        let flagged = |cast, flag| ActionPlay { flags: vec![(SWING, flag)], ..play(cast, [SWING, 0, 0], Some(0.0), 1) };
        let mut a = figure();
        a.start_action(&flagged(5, 1), 0.0, 0.0, &table());
        at(&mut a, 0.0);
        assert!(!a.actions.ready(0.0));
        at(&mut a, 400.0);
        assert!(!a.actions.ready(400.0));
        // After one that draws, it starts the time; with 8 the weapon goes at once.
        a.start_action(&play(6, [0, LOOP, 0], None, 1), 0.0, 1000.0, &table());
        at(&mut a, 1000.0);
        a.start_action(&flagged(7, 1), 0.0, 1100.0, &table());
        at(&mut a, 1100.0);
        assert!(a.actions.ready(3099.0) && !a.actions.ready(3100.0));
        a.start_action(&flagged(8, 9), 0.0, 1200.0, &table());
        at(&mut a, 1200.0);
        assert!(!a.actions.ready(1200.0));
    }

    #[test]
    fn the_hand_closes_on_a_drawn_weapon_and_a_sequence_sheathes_it() {
        let mut a = figure();
        for (sequence_id, start_ms, end_ms) in [(164, 3201, 3600), (645, 2001, 2500)] {
            a.sequences.push(Animation { sequence_id, weight: 100, start_ms, end_ms, ..Default::default() });
        }
        // `Sheath_Rt`, 200 ms into 645.
        a.events.push(ModelEvent { time_ms: 2201, event: 56 });
        // The third bone is a finger, and the sheathing holds the second.
        let table = BonePriorities::from_rows([(1, 0, 10), (6, 5, 32), (33, 0, 15), (33, 1, 35)]);
        let sequences = [[645, 0], [651, 0], [650, 0]];
        let rest = WeaponUse { class: 2, sequences, sheathed: Some(true), told: 1, ..Default::default() };
        a.tell_weapon(&rest, 0.0, &table);
        assert_eq!((at(&mut a, 0.0), a.actions.showing()), ([0.0; 3], false));
        a.tell_weapon(&WeaponUse { in_combat: true, ..rest }, 100.0, &table);
        assert_eq!(at(&mut a, 249.0), [0.0; 3]);
        assert_eq!(at(&mut a, 250.0), [0.0, 0.0, 50.0]);
        // Out of combat: the hand holds on until the model leaves it, and lets go over 150 ms.
        a.tell_weapon(&rest, 300.0, &table);
        assert_eq!(at(&mut a, 310.0), [20.0, 20.0, 50.0]);
        assert_eq!((at(&mut a, 499.0), a.actions.weapon.sheathed()), ([20.0, 20.0, 50.0], [false; 2]));
        at(&mut a, 500.0);
        assert_eq!((at(&mut a, 660.0), a.actions.weapon.sheathed()), ([20.0; 3], [true; 2]));
        // The sequence over, the figure stands.
        at(&mut a, 800.0);
        assert_eq!((at(&mut a, 960.0), a.actions.showing()), ([0.0; 3], false));
    }

    #[test]
    fn a_channels_sequences_take_what_the_stronger_ones_leave() {
        let shares = |parts: &[(usize, (i32, u32), f32)]| {
            let list = on_bone(parts.iter().copied());
            list.on[..list.len].iter().map(|s| (s.part, (s.share * 1000.0).round() / 1000.0)).collect::<Vec<_>>()
        };
        let (stand, run) = ((10, 0), (30, 0));
        // A run 40% in over a stand: nothing is left to a hand's pose, which does not hold this bone.
        assert_eq!(shares(&[(0, stand, 0.6), (0, run, 0.4), (3, (0, 1), 1.0)]), [(1, 0.4), (0, 0.6)]);
        // A sheathing sequence (15) between them takes all the run leaves, and half of it when it is half in.
        assert_eq!(shares(&[(0, stand, 0.6), (0, run, 0.4), (5, (15, 1), 1.0)]), [(1, 0.4), (2, 0.6)]);
        assert_eq!(shares(&[(0, stand, 0.6), (0, run, 0.4), (5, (15, 1), 0.5)]), [(1, 0.4), (2, 0.3), (0, 0.3)]);
        // Equals of two channels cover as much as the one that takes the most.
        assert_eq!(shares(&[(0, stand, 1.0), (1, (40, 1), 0.5), (2, (40, 1), 0.3)]), [(1, 0.313), (2, 0.188), (0, 0.5)]);
        // Two of a rank on one channel, faded in, hold it whole.
        assert_eq!(shares(&[(0, stand, 1.0), (1, (40, 1), 0.3), (1, (40, 1), 0.7)]), [(2, 0.7), (1, 0.3)]);
        // The four strongest count, and what they leave goes to the last.
        let five = [(0, (1, 0), 1.0), (1, (5, 0), 0.5), (2, (4, 0), 0.5), (3, (3, 0), 0.5), (4, (2, 0), 0.5)];
        let list = on_bone(five.into_iter());
        assert_eq!((list.len, list.on[3].part, list.on[3].takes), (4, 4, 1.0));
    }

    #[test]
    fn a_run_fades_in_over_a_stand_with_a_weapon_in_the_hand() {
        let mut a = figure();
        a.sequences.push(Animation { sequence_id: 164, weight: 100, start_ms: 3201, end_ms: 3600, ..Default::default() });
        // The third bone is a finger; the hand's pose leaves the others untransformed.
        let table = BonePriorities::from_rows([(1, 0, 10), (2, 0, 30), (6, 5, 32)]);
        // The bones stand at 10 and run at 20 here, so that nothing of the hand's pose can pass for a stand.
        let mut bones = (*a.bones).clone();
        for key in bones.iter_mut().flat_map(|b| b.translation.iter_mut()).filter(|k| k.0 <= 2000) {
            key.1[0] += 10.0;
        }
        a.bones = bones.into();
        a.tell_weapon(&WeaponUse { class: 2, sheathed: Some(false), told: 1, ..Default::default() }, 0.0, &table);
        assert_eq!(at(&mut a, 10.0), [10.0, 10.0, 50.0]);
        a.play(&[152], 100.0, &HashMap::new(), None, Some(100.0));
        for t in 1..10 {
            let x = 10.0 + t as f32;
            assert_eq!(at(&mut a, 100.0 + 10.0 * t as f32), [x, x, 50.0]);
        }
        assert_eq!(at(&mut a, 210.0), [20.0, 20.0, 50.0]);
        a.play(&[150], 300.0, &HashMap::new(), None, Some(100.0));
        assert_eq!(at(&mut a, 350.0), [15.0, 15.0, 50.0]);
    }

    #[test]
    fn the_legs_run_under_an_upper_body_cast() {
        let mut a = figure();
        a.play(&[152], 0.0, &HashMap::new(), None, Some(0.0));
        a.start_action(&play(5, [0, LOOP, 0], None, 1), 0.0, 0.0, &table());
        assert_eq!(at(&mut a, 10.0), [10.0, 30.0, 10.0]);
        // A whole body action holds the legs too.
        a.start_action(&play(6, [SWING, 0, 0], Some(0.0), 2), 0.0, 20.0, &table());
        assert_eq!(at(&mut a, 30.0), [50.0; 3]);
        // After it the cast goes on.
        at(&mut a, 600.0);
        assert_eq!(at(&mut a, 800.0), [10.0, 30.0, 10.0]);
    }

    #[test]
    fn a_weaker_play_does_not_interrupt() {
        let mut a = figure();
        a.start_action(&play(5, [0, LOOP, 0], None, 5), 0.0, 0.0, &table());
        at(&mut a, 0.0);
        a.start_action(&play(6, [SWING, 0, 0], Some(0.0), 2), 0.0, 10.0, &table());
        assert_eq!(at(&mut a, 20.0), [30.0; 3]);
        assert_eq!(a.actions.list.len(), 1);
        // Unless it is forced.
        let forced = ActionPlay { force: true, ..play(7, [SWING, 0, 0], Some(0.0), 2) };
        a.start_action(&forced, 0.0, 30.0, &table());
        assert_eq!(at(&mut a, 40.0), [50.0; 3]);
    }

    #[test]
    fn a_death_covers_everything_and_holds() {
        let mut a = figure();
        a.start_action(&play(5, [0, LOOP, 0], None, 5), 0.0, 0.0, &table());
        assert_eq!(at(&mut a, 0.0), [30.0; 3]);
        // The first of the death's sequences the model has, over the cast still looping.
        a.die(&[999, 150, SWING], 0, 10.0, false, &table());
        assert_eq!(at(&mut a, 20.0), [50.0; 3]);
        assert_eq!(at(&mut a, 9000.0), [50.0; 3]);
        a.actions.stop(5);
        at(&mut a, 9010.0);
        // Back on its feet.
        a.play(&[150], 9500.0, &HashMap::new(), None, Some(0.0));
        assert_eq!(at(&mut a, 9600.0), [0.0; 3]);
        // First seen dead, it lies in the last frame.
        let mut a = figure();
        a.die(&[SWING], 0, 10.0, true, &table());
        assert_eq!(a.current().track_time(10.0), 3600.0);
    }

    #[test]
    fn a_state_that_is_over_ends_its_timed_sequence() {
        let mut a = figure();
        a.start_action(&play(5, [0, LOOP, DEATH], Some(60_000.0), 1), 0.0, 0.0, &table());
        assert_eq!(at(&mut a, 0.0), [30.0; 3]);
        // A cast's end leaves it its time.
        a.actions.stop(5);
        assert_eq!(at(&mut a, 100.0), [30.0; 3]);
        a.actions.end_all(5);
        assert_eq!(at(&mut a, 200.0), [40.0; 3]);
        at(&mut a, 400.0);
        assert_eq!(at(&mut a, 600.0), [0.0; 3]);
    }

    #[test]
    fn a_timed_effect_speeds_up_to_fit() {
        let mut a = figure();
        // Birth and death (698 ms) in half their time: no loop between them.
        a.start_action(&play(5, [BIRTH, LOOP, DEATH], Some(349.0), 1), 0.0, 0.0, &table());
        assert_eq!(at(&mut a, 0.0), [20.0; 3]);
        assert_eq!(at(&mut a, 251.0), [40.0; 3]);
        at(&mut a, 360.0);
        assert_eq!(at(&mut a, 600.0), [0.0; 3]);
    }

    #[test]
    fn events_are_heard_once_each_time() {
        let mut a = figure();
        // Standing (0..1000) has one at 400, running (1001..2000) one at its start, the swing one 100 ms in.
        a.events = [(400, 29), (1001, 30), (3301, 2)].map(|(time_ms, event)| ModelEvent { time_ms, event }).to_vec();
        let hear = |a: &mut Animator, from, to| {
            let mut heard = Vec::new();
            a.advance_hearing(from, to, |e| match e {
                ModelCue::Event(e) => heard.push(e),
                other => panic!("{other:?}"),
            });
            heard
        };
        assert_eq!(hear(&mut a, 0.0, 400.0), [0u32; 0]);
        assert_eq!(hear(&mut a, 400.0, 410.0), [29]);
        assert_eq!(hear(&mut a, 410.0, 1400.0), [0u32; 0]);
        assert_eq!(hear(&mut a, 1400.0, 1500.0), [29]);
        // A change of sequence: the one before is heard up to it, the new one from its start.
        a.start_sequence(152, 2410.0, Some(50.0));
        assert_eq!(hear(&mut a, 2390.0, 2420.0), [29, 30]);
        // An action's are heard over the legs'.
        a.start_action(&play(5, [SWING, 0, 0], Some(0.0), 1), 0.0, 2420.0, &table());
        assert_eq!(hear(&mut a, 2420.0, 2430.0), [0u32; 0]);
        assert_eq!(hear(&mut a, 2430.0, 2600.0), [2]);
    }

    #[test]
    fn events_and_missing_sequences() {
        let mut a = figure();
        assert_eq!(a.event_time(&[999, SWING], 2, 0), Some(100.0));
        assert_eq!(a.event_time(&[BIRTH], 2, 0), None);
        // An effect the model has only part of does not play, nor one that falls back to standing.
        a.start_action(&play(5, [BIRTH, 999, 0], None, 1), 0.0, 0.0, &table());
        a.start_action(&ActionPlay { sequences: [vec![999, 150], vec![], vec![]], ..play(5, [0; 3], None, 1) }, 0.0, 0.0, &table());
        assert!(a.actions.list.is_empty());
        // A delayed one waits, and never plays if its cast ends first.
        a.start_action(&ActionPlay { delay_ms: 100.0, ..play(5, [0, LOOP, 0], None, 1) }, 50.0, 0.0, &table());
        assert_eq!(at(&mut a, 140.0), [0.0; 3]);
        a.actions.stop(5);
        assert_eq!(at(&mut a, 160.0), [0.0; 3]);
    }
}
