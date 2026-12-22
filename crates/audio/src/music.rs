//! Music: segments of tracks played one after the other, each starting on the sample the last one's exit cue falls on.

use std::collections::HashMap;

use crate::engine::{frames, Picker, World};
use crate::hirc::{Object, PlaylistItem};
use crate::voice::{Block, MediaRef, Stretch, Voice};

/// Segments in a row with no length before the music is given up.
const MAX_EMPTY: u32 = 16;

/// What picks the next segment.
pub(crate) enum Cursor {
    Once(Option<u32>),
    Playlist(Playlist),
}

impl Cursor {
    fn next(&mut self, world: &mut World) -> Option<u32> {
        match self {
            Cursor::Once(segment) => segment.take(),
            Cursor::Playlist(playlist) => playlist.next(world),
        }
    }
}

/// Where a music playlist is in its tree of groups.
///
/// **PROVISIONAL**: a group's kind is read as 0 all in order, 1 the next one each time, 2 all at random, 3 a random one
/// each time. It fits the data (only 2 and 3 shuffle, and 3's children are mostly alternatives of each other).
pub(crate) struct Playlist {
    items: Vec<PlaylistItem>,
    /// Each item's children, by index.
    children: Vec<Vec<usize>>,
    /// The groups we are in, outermost first.
    stack: Vec<Visit>,
    /// What the groups that play one child at a time picked last.
    pickers: HashMap<usize, Picker>,
}

struct Visit {
    item: usize,
    /// Rounds left, `None` for ever.
    rounds: Option<u32>,
    /// The children still to play this round, last first.
    queue: Vec<usize>,
}

impl Playlist {
    pub fn new(items: Vec<PlaylistItem>) -> Playlist {
        let mut children = vec![Vec::new(); items.len()];
        // Depth first: an item belongs to the innermost group before it that still misses children.
        let mut open: Vec<(usize, u32)> = Vec::new();
        for (i, item) in items.iter().enumerate() {
            if let Some((parent, missing)) = open.last_mut() {
                children[*parent].push(i);
                *missing -= 1;
            }
            open.push((i, item.children));
            while open.last().is_some_and(|(_, missing)| *missing == 0) {
                open.pop();
            }
        }
        let mut playlist = Playlist { items, children, stack: Vec::new(), pickers: HashMap::new() };
        if !playlist.items.is_empty() {
            playlist.enter(0);
        }
        playlist
    }

    fn enter(&mut self, item: usize) {
        let loops = u32::from(self.items[item].loops);
        self.stack.push(Visit { item, rounds: (loops > 0).then_some(loops), queue: Vec::new() });
    }

    /// The children a group plays in one round, last first.
    fn round(&mut self, index: usize, world: &mut World) -> Vec<usize> {
        let (item, children) = (&self.items[index], &self.children[index]);
        if children.is_empty() {
            return if item.segment != 0 { vec![index] } else { Vec::new() };
        }
        let weights: Vec<u32> = children.iter().map(|c| self.items[*c].weight).collect();
        let (sequence, count) = (item.kind < 2, if item.kind % 2 == 0 { children.len() } else { 1 });
        let picker = self.pickers.entry(index).or_default();
        let mut picks: Vec<usize> = (0..count)
            .filter_map(|_| picker.pick(&weights, sequence, item.shuffle, item.avoid_repeat.into(), world))
            .map(|i| children[i])
            .collect();
        picks.reverse();
        picks
    }

    fn next(&mut self, world: &mut World) -> Option<u32> {
        // Enough for any tree; a group with nothing to play would go round for ever.
        for _ in 0..1000 {
            let visit = self.stack.last_mut()?;
            let item = visit.item;
            match visit.queue.pop() {
                Some(child) if child == item => return Some(self.items[item].segment),
                Some(child) => self.enter(child),
                None if visit.rounds == Some(0) => {
                    self.stack.pop();
                }
                None => {
                    visit.rounds = visit.rounds.map(|n| n - 1);
                    let queue = self.round(item, world);
                    self.stack.last_mut()?.queue = queue;
                }
            }
        }
        None
    }
}

/// A segment being played, from its entry cue on.
struct Playing {
    /// The clips, each with the frame it starts at.
    clips: Vec<(usize, Voice)>,
    /// Frames played.
    at: usize,
    /// The exit cue, where the next segment starts.
    exit: usize,
}

impl Playing {
    /// **PROVISIONAL**: what a segment has before its entry cue is not played, nor do its transition's fades apply.
    fn new(world: &mut World, segment: u32) -> Option<Playing> {
        let Some(Object::Segment(_, tracks, segment)) = world.object(segment) else { return None };
        let entry = segment.markers.first().map_or(0.0, |m| m.1);
        let exit = segment.markers.last().map_or(segment.duration, |m| m.1);
        let mut clips = Vec::new();
        for track in tracks {
            let Some(Object::Track(_, t)) = world.object(*track) else { continue };
            for clip in &t.clips {
                let Some(source) = t.sources.iter().find(|s| s.id == clip.source && s.is_file()) else { continue };
                let start = clip.play_at + clip.begin_trim - entry;
                let length = clip.duration - clip.begin_trim + clip.end_trim;
                // A clip running since before the entry cue is joined partway.
                let late = (-start).max(0.0);
                if length <= late || clip.duration <= 0.0 || start >= exit - entry {
                    continue;
                }
                let stretch = Stretch {
                    start: (clip.begin_trim + late).rem_euclid(clip.duration),
                    length: Some(length - late),
                };
                clips.push((frames(start.max(0.0)), *track, MediaRef::of(source), stretch));
            }
        }
        // A clip longer than its media goes round it again, as the login theme's do for their last moments.
        let clips = clips.into_iter().map(|(at, track, media, s)| (at, Voice::new(world, track, media, s, 0)));
        let clips = clips.collect();
        Some(Playing { clips, at: 0, exit: frames((exit - entry).max(0.0)) })
    }

    /// Whether the media of all its clips is here. Asks about each, as that is also what keeps them.
    fn ready(&self, world: &mut World) -> bool {
        self.clips.iter().filter(|(_, voice)| !voice.ready(world)).count() == 0
    }
}

pub(crate) struct Music {
    cursor: Cursor,
    current: Option<Playing>,
    /// Made ready ahead, so that its media is here when it starts.
    next: Option<Playing>,
    /// Clips ringing on after their segment's exit cue.
    tails: Vec<Voice>,
    /// Told to end with the segment playing, where its exit cue is.
    finishing: bool,
    /// With no segment left, the last block's frame where that began.
    left: usize,
}

impl Music {
    pub fn new(world: &mut World, cursor: Cursor) -> Music {
        let mut music = Music { cursor, current: None, next: None, tails: Vec::new(), finishing: false, left: 0 };
        music.advance(world);
        music.advance(world);
        music
    }

    fn advance(&mut self, world: &mut World) {
        self.current = self.next.take();
        self.next = self.cursor.next(world).and_then(|s| Playing::new(world, s));
    }

    /// End at the playing segment's exit cue, or (until then) go on after all.
    pub fn finish(&mut self, finish: bool) {
        self.finishing = finish;
    }

    /// Where in the last block the last segment's exit cue was, `None` while there are segments. What rings on after
    /// it may still be heard.
    pub fn left(&self) -> Option<usize> {
        self.current.is_none().then_some(self.left)
    }

    /// Whether what it starts with is here. Also keeps that from being dropped until then.
    pub fn ready(&self, world: &mut World) -> bool {
        self.current.as_ref().is_none_or(|playing| playing.ready(world))
    }

    pub fn run(&mut self, world: &mut World, block: &mut Block, from: usize) -> Option<usize> {
        // The next segment may be minutes away: its media has to stay until then.
        if let Some(next) = &self.next {
            next.ready(world);
        }
        self.left = from;
        self.tails.retain_mut(|voice| voice.run(world, block, from).is_none());
        let mut at = from;
        let mut empty = 0;
        while let Some(playing) = &mut self.current {
            // All of a segment's clips start together.
            if playing.at == 0 && !playing.ready(world) {
                return None;
            }
            let (position, room) = (playing.at, block.frames() - at);
            playing.clips.retain_mut(|(start, voice)| {
                *start >= position + room || voice.run(world, block, at + start.saturating_sub(position)).is_none()
            });
            let left = playing.exit - position;
            if left > room {
                playing.at += room;
                return None;
            }
            empty = if left == 0 { empty + 1 } else { 0 };
            at += left;
            self.tails.extend(playing.clips.drain(..).map(|(_, voice)| voice));
            if self.finishing || empty > MAX_EMPTY {
                self.current = None;
            } else {
                self.advance(world);
            }
            self.left = at;
        }
        self.tails.is_empty().then_some(at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(segment: u32, children: u32, kind: u32, loops: u16) -> PlaylistItem {
        PlaylistItem { segment, children, kind, loops, weight: 50_000, avoid_repeat: 1, shuffle: false }
    }

    fn play(items: Vec<PlaylistItem>, count: usize) -> Vec<u32> {
        let mut world = World::new(1);
        let mut playlist = Playlist::new(items);
        std::iter::from_fn(|| playlist.next(&mut world)).take(count).collect()
    }

    #[test]
    fn playlists_nest_and_loop() {
        // [a a [b c]x2 d]
        let items = vec![
            item(0, 3, 0, 1),
            item(1, 0, u32::MAX, 2),
            item(0, 2, 0, 2),
            item(2, 0, u32::MAX, 1),
            item(3, 0, u32::MAX, 1),
            item(4, 0, u32::MAX, 1),
        ];
        assert_eq!(play(items, 99), [1, 1, 2, 3, 2, 3, 4]);
    }

    #[test]
    fn step_groups_play_one_child_a_round() {
        let items = vec![item(0, 2, 1, 0), item(1, 0, u32::MAX, 1), item(2, 0, u32::MAX, 1)];
        assert_eq!(play(items, 5), [1, 2, 1, 2, 1]);
        // A group of nothing ends instead of going round for ever.
        assert_eq!(play(vec![item(0, 0, 0, 0)], 5), []);
    }
}
