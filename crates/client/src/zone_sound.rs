//! A zone's music and ambience: the kits of `SoundZoneKit.tbl`, the layers the frame's one is put together from, and
//! when its events are posted (`spec/rules/audio.md` §7.3 to §7.5). Events are `SoundEvent` IDs here; what posts them is
//! a [`Poster`], so that all of it runs without the sound system.

use std::collections::HashMap;

use openstar_audio::Handle;

/// How long something is faded out that has no event to stop it, in milliseconds (`FUN_1400b9e10`).
const STOP_FADE: u32 = 500;
/// Ambience that ended starts over this long after its last start, in milliseconds (`FUN_1400bbca0`).
const AMBIENCE_WAIT: u64 = 5000;
/// Music does not start over sooner than this after its last start, in milliseconds. Ours: an event that plays nothing
/// for a reason other than [`Handle::is_empty`] would otherwise be posted every frame.
const MUSIC_WAIT: u64 = 1000;

/// The game objects the two are posted on, so that stopping all on one leaves the other alone.
pub const MUSIC: u64 = 1;
pub const AMBIENCE: u64 = 2;

/// A `SoundMusicSet.tbl` row. Its default is silence.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MusicSet {
    pub start: u32,
    pub stop: u32,
    /// The least and the most seconds before music that ended starts over.
    pub restart: (f32, f32),
    /// Bit 0: music with another intro does not wait for this one's to end.
    pub flags: u32,
}

impl MusicSet {
    /// The row as the client keeps it: no negative times, and in order.
    pub fn new(start: u32, stop: u32, (least, most): (f32, f32), flags: u32) -> MusicSet {
        let (a, b) = (least.max(0.0), most.max(0.0));
        MusicSet { start, stop, restart: (a.min(b), a.max(b)), flags }
    }
}

/// What a kit sets, `None` for what it leaves to others (`FUN_1400ba340`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Kit {
    pub music: Option<MusicSet>,
    pub intro: Option<u32>,
    /// Seconds before the intro is played again.
    pub intro_wait: Option<f32>,
    pub mood: Option<u32>,
    pub day: Option<u32>,
    pub night: Option<u32>,
    /// The ambience under water.
    pub under: Option<u32>,
    pub stop: Option<u32>,
    pub pre_stop: Option<u32>,
}

/// A kit's row, before what it inherits.
#[derive(Debug, Clone, Copy, Default)]
pub struct KitRow {
    pub zone: u32,
    /// A kit to inherit from, if above 0.
    pub parent: i32,
    /// Two bits a field: 0 inherits it, 2 leaves it unset, else it is the row's.
    pub inherit: u32,
    /// Every field, as if all were its own.
    pub values: Kit,
}

/// A field by its two bits of `inheritFlags`.
fn field<T>(inherit: u32, shift: u32, own: Option<T>, parent: Option<T>) -> Option<T> {
    match inherit >> shift & 3 {
        0 => parent,
        2 => None,
        _ => own,
    }
}

impl Kit {
    fn inherit(row: &KitRow, parent: Kit) -> Kit {
        let (flags, own) = (row.inherit, row.values);
        Kit {
            music: field(flags, 0, own.music, parent.music),
            intro: field(flags, 2, own.intro, parent.intro),
            intro_wait: field(flags, 4, own.intro_wait, parent.intro_wait),
            mood: field(flags, 6, own.mood, parent.mood),
            day: field(flags, 8, own.day, parent.day),
            night: field(flags, 10, own.night, parent.night),
            stop: field(flags, 12, own.stop, parent.stop),
            pre_stop: field(flags, 14, own.pre_stop, parent.pre_stop),
            under: field(flags, 22, own.under, parent.under),
        }
    }

    /// This kit as it is heard under water, where its ambience is another by day and by night alike (`FUN_1400bbca0`).
    pub fn under_water(self) -> Kit {
        Kit { day: self.under, night: self.under, ..self }
    }

    /// This kit laid over another: each field is the upper one's that is set (`FUN_1400ba9f0`).
    pub fn over(self, below: Kit) -> Kit {
        Kit {
            music: self.music.or(below.music),
            intro: self.intro.or(below.intro),
            intro_wait: self.intro_wait.or(below.intro_wait),
            mood: self.mood.or(below.mood),
            day: self.day.or(below.day),
            night: self.night.or(below.night),
            stop: self.stop.or(below.stop),
            pre_stop: self.pre_stop.or(below.pre_stop),
            under: self.under.or(below.under),
        }
    }
}

/// Every kit with what it inherits, and the zones'.
#[derive(Debug, Default)]
pub struct Kits {
    kits: HashMap<u32, Kit>,
    /// `WorldZone.tbl`: each zone's parent and kit, 0 for none.
    zones: HashMap<u32, (u32, u32)>,
}

impl Kits {
    /// `FUN_1400bbe10`. A kit inherits from the one it names or, where its zone names it back, from that of the nearest
    /// zone above its own that has one.
    pub fn new(rows: &HashMap<u32, KitRow>, zones: HashMap<u32, (u32, u32)>) -> Kits {
        let mut kits = Kits { kits: HashMap::new(), zones };
        for id in rows.keys() {
            kits.build(rows, *id, &mut Vec::new());
        }
        kits
    }

    /// `below` are the kits being built that inherit from this one: a circle of them ends in nothing set.
    fn build(&mut self, rows: &HashMap<u32, KitRow>, id: u32, below: &mut Vec<u32>) -> Kit {
        if let Some(kit) = self.kits.get(&id) {
            return *kit;
        }
        let Some(row) = rows.get(&id).filter(|_| !below.contains(&id)) else { return Kit::default() };
        let parent = if row.parent > 0 {
            Some(row.parent as u32)
        } else {
            let above = self.zones.get(&row.zone).filter(|zone| zone.1 == id).map(|zone| zone.0);
            (above.and_then(|above| self.nearest(above)))
                .filter(|(zone, kit)| rows.get(kit).is_some_and(|row| row.zone == *zone))
                .map(|(_, kit)| kit)
        };
        below.push(id);
        let parent = parent.map_or(Kit::default(), |parent| self.build(rows, parent, below));
        below.pop();
        let kit = Kit::inherit(row, parent);
        self.kits.insert(id, kit);
        kit
    }

    /// The first zone with a kit, from `zone` up, and that kit.
    fn nearest(&self, zone: u32) -> Option<(u32, u32)> {
        let mut at = zone;
        // The client gives up after 1000 as well.
        for _ in 0..1000 {
            match *self.zones.get(&at)? {
                (parent, 0) => at = parent,
                (_, kit) => return Some((at, kit)),
            }
        }
        None
    }

    pub fn kit(&self, id: u32) -> Kit {
        self.kits.get(&id).copied().unwrap_or_default()
    }

    /// The kit of a zone: its own or the nearest above it (`FUN_1406139c0`).
    pub fn of_zone(&self, zone: u32) -> Kit {
        self.nearest(zone).map_or(Kit::default(), |(_, kit)| self.kit(kit))
    }
}

/// What posts events, by their `SoundEvent` IDs.
pub trait Poster {
    fn post(&mut self, event: u32, object: u64) -> Handle;
    fn stop(&mut self, handle: &Handle, fade_ms: u32);
}

/// One event kept playing on a game object, and what stops it (`FUN_1400b9e10`, `FUN_1400b9fd0`, `FUN_1400b9de0`).
#[derive(Debug, Default)]
struct Channel {
    object: u64,
    start: u32,
    stop: u32,
    playing: Option<Handle>,
    started: u64,
    /// When what it started was over, until something else is set.
    ended: Option<u64>,
}

impl Channel {
    /// An event the banks have nothing of counts as none: the client gets each event ready before it sets it, and
    /// sets nothing in its place when it cannot (`FUN_1400bb4e0`), so what played stops and nothing starts over.
    /// Ours finds out by posting it once. An `intro` like that is passed over for the music.
    fn notice_end(&mut self, now: u64, intro: bool) {
        let Some(handle) = &self.playing else { return };
        if handle.is_empty() && !intro {
            (self.playing, self.start) = (None, 0);
        } else if handle.is_over() {
            self.playing = None;
            self.ended = Some(now);
        }
    }

    /// Stop what is playing, with `pre_stop` or its own event for it, and play `start` next.
    fn set(&mut self, start: u32, stop: u32, pre_stop: u32, out: &mut dyn Poster) {
        if let Some(handle) = self.playing.take() {
            match if pre_stop != 0 { pre_stop } else { self.stop } {
                0 => out.stop(&handle, STOP_FADE),
                event => {
                    out.post(event, self.object);
                }
            }
        }
        (self.start, self.stop, self.ended) = (start, stop, None);
    }

    /// Start what was set, after the event `before`.
    fn pump(&mut self, now: u64, before: u32, out: &mut dyn Poster) {
        if self.start == 0 || self.playing.is_some() || self.ended.is_some() {
            return;
        }
        if before != 0 {
            out.post(before, self.object);
        }
        self.started = now;
        self.playing = Some(out.post(self.start, self.object));
    }
}

/// The music and the ambience playing.
#[derive(Debug)]
pub struct ZoneSound {
    music: Channel,
    start: u32,
    start_due: bool,
    intro: u32,
    intro_due: bool,
    /// The intro playing and the milliseconds before it may be played again.
    intro_playing: Option<(u32, u64)>,
    /// When each intro that was played may be again.
    heard: HashMap<u32, u64>,
    mood: u32,
    /// Milliseconds before music that ended starts over.
    delay: u64,
    ambience: Channel,
    ambient: u32,
    random: u64,
}

impl ZoneSound {
    /// `seed` is what the restart delays follow from.
    pub fn new(seed: u64) -> ZoneSound {
        ZoneSound {
            music: Channel { object: MUSIC, ..Channel::default() },
            start: 0,
            start_due: false,
            intro: 0,
            intro_due: false,
            intro_playing: None,
            heard: HashMap::new(),
            mood: 0,
            delay: 0,
            ambience: Channel { object: AMBIENCE, ..Channel::default() },
            ambient: 0,
            random: seed | 1,
        }
    }

    /// Play a kit, at night or by day. Called every frame; `now` is a clock in milliseconds.
    pub fn update(&mut self, kit: &Kit, night: bool, now: u64, out: &mut dyn Poster) {
        self.update_music(kit, now, out);
        self.update_ambience(kit, night, now, out);
    }

    /// `FUN_1400bb6b0`.
    fn update_music(&mut self, kit: &Kit, now: u64, out: &mut dyn Poster) {
        let set = kit.music.unwrap_or_default();
        let intro = kit.intro.unwrap_or(0);
        self.start_due |= std::mem::replace(&mut self.start, set.start) != set.start;
        self.intro_due |= std::mem::replace(&mut self.intro, intro) != intro;
        self.music.notice_end(now, self.intro_playing.is_some());
        if let Some((playing, wait)) = self.intro_playing {
            if self.music.ended.is_some() || (set.flags & 1 != 0 && playing != intro) {
                self.heard.insert(playing, now + wait);
                self.intro_playing = None;
            }
        }
        let over = (self.music.ended).is_some_and(|at| now > at + self.delay && now > self.music.started + MUSIC_WAIT);
        self.start_due |= over && (set.start != 0 || intro != 0);
        let mood = kit.mood.unwrap_or(0);
        if std::mem::replace(&mut self.mood, mood) != mood && mood != 0 && self.music.playing.is_some() {
            out.post(mood, MUSIC);
        }

        if intro != 0 && (self.intro_due || over) && self.heard.get(&intro).is_none_or(|until| now > *until) {
            self.music.set(intro, set.stop, 0, out);
            self.intro_due = false;
            let wait = f64::from(kit.intro_wait.unwrap_or(0.0)) * 1000.0;
            self.intro_playing = Some((intro, wait as u64));
            self.delay = self.draw_delay(&set);
        }
        if self.intro_playing.is_none() && self.start_due {
            self.music.set(set.start, set.stop, 0, out);
            self.start_due = false;
            self.delay = self.draw_delay(&set);
        }
        self.music.pump(now, mood, out);
    }

    /// `FUN_1400bbca0`. Under water the kit is [`Kit::under_water`]'s.
    fn update_ambience(&mut self, kit: &Kit, night: bool, now: u64, out: &mut dyn Poster) {
        let ambient = if night { kit.night } else { kit.day }.unwrap_or(0);
        self.ambience.notice_end(now, false);
        let changed = std::mem::replace(&mut self.ambient, ambient) != ambient;
        let over = self.ambience.ended.is_some() && now > self.ambience.started + AMBIENCE_WAIT;
        if changed || (over && ambient != 0) {
            self.ambience.set(ambient, kit.stop.unwrap_or(0), kit.pre_stop.unwrap_or(0), out);
        }
        self.ambience.pump(now, 0, out);
    }

    /// Between the set's least and most (xorshift), in milliseconds.
    fn draw_delay(&mut self, set: &MusicSet) -> u64 {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 7;
        self.random ^= self.random << 17;
        let (least, most) = set.restart;
        ((least + (most - least) * ((self.random >> 40) as f32 / (1u64 << 24) as f32)) * 1000.0) as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes down what is posted, and holds what was started until told it is over.
    #[derive(Default)]
    struct Log {
        posts: Vec<u32>,
        fades: usize,
        playing: HashMap<u32, Handle>,
    }

    impl Log {
        fn take(&mut self) -> Vec<u32> {
            std::mem::take(&mut self.posts)
        }
    }

    impl Poster for Log {
        fn post(&mut self, event: u32, _: u64) -> Handle {
            self.posts.push(event);
            let handle = Handle::default();
            self.playing.insert(event, handle.clone());
            handle
        }
        fn stop(&mut self, _: &Handle, _: u32) {
            self.fades += 1;
        }
    }

    fn music(start: u32, stop: u32, restart: f32, flags: u32) -> Kit {
        let set = MusicSet::new(start, stop, (restart, restart), flags);
        Kit { music: Some(set), ..Kit::default() }
    }

    #[test]
    fn kits_inherit_from_the_zones_above() {
        let all = |n: u32| Kit { mood: Some(n), day: Some(n + 1), night: Some(n + 2), ..Kit::default() };
        let row = |zone, parent, inherit, n| KitRow { zone, parent, inherit, values: all(n) };
        // Kit 10 of zone 1 sets mood, day and night. 20 of zone 3, two below it, has its own mood and no night.
        // 30 names kit 20, 40's zone names another kit, and 50 and 51 each other.
        let rows = HashMap::from([
            (10, row(1, -1, 1 << 6 | 1 << 8 | 1 << 10, 100)),
            (20, row(3, -1, 3 << 6 | 2 << 10, 200)),
            (30, row(0, 20, 1 << 8, 300)),
            (40, row(4, 0, 0, 400)),
            (50, row(0, 51, 1 << 6, 500)),
            (51, row(0, 50, 1 << 8, 510)),
        ]);
        let zones = HashMap::from([(1, (0, 10)), (2, (1, 0)), (3, (2, 20)), (4, (1, 10)), (5, (4, 0)), (6, (6, 0))]);
        let kits = Kits::new(&rows, zones);
        let fields = |kit: Kit| (kit.mood, kit.day, kit.night);
        assert_eq!(fields(kits.kit(20)), (Some(200), Some(101), None));
        assert_eq!(fields(kits.kit(30)), (Some(200), Some(301), None));
        assert_eq!(kits.kit(40), Kit::default());
        assert_eq!((kits.kit(50).mood, kits.kit(51).day), (Some(500), Some(511)));
        // Zones with no kit have the nearest one's above them.
        assert_eq!(kits.of_zone(5), kits.kit(10));
        assert_eq!((kits.of_zone(6), kits.of_zone(99)), (Kit::default(), Kit::default()));
        let over = kits.kit(20).over(Kit { night: Some(7), mood: Some(8), ..Kit::default() });
        assert_eq!(fields(over), (Some(200), Some(101), Some(7)));
    }

    #[test]
    fn ambience_is_another_under_water() {
        let (mut sound, mut log) = (ZoneSound::new(1), Log::default());
        let kit = Kit { day: Some(3), night: Some(4), under: Some(5), stop: Some(6), ..music(10, 0, 0.0, 0) };
        sound.update(&kit, false, 0, &mut log);
        sound.update(&kit.under_water(), true, 100, &mut log);
        // The music goes on.
        assert_eq!(log.take(), [10, 3, 6, 5]);
        sound.update(&kit, true, 200, &mut log);
        sound.update(&Kit { under: None, ..kit }.under_water(), true, 300, &mut log);
        assert_eq!(log.take(), [6, 4, 6]);
    }

    #[test]
    fn music_goes_on_through_kits_with_the_same() {
        let (mut sound, mut log) = (ZoneSound::new(1), Log::default());
        let mut kit = Kit { mood: Some(5), ..music(10, 11, 0.0, 0) };
        sound.update(&kit, false, 0, &mut log);
        assert_eq!(log.take(), [5, 10]);
        // Another stop event and mood: only the mood is posted, and at once.
        kit = Kit { mood: Some(6), ..music(10, 12, 0.0, 0) };
        sound.update(&kit, false, 10, &mut log);
        sound.update(&kit, false, 20, &mut log);
        assert_eq!(log.take(), [6]);
        // Other music: the event that goes with what was playing stops it.
        sound.update(&music(20, 0, 0.0, 0), false, 30, &mut log);
        assert_eq!((log.take(), log.fades), (vec![11, 20], 0));
        // With none, it is faded out. Then nothing plays.
        sound.update(&Kit::default(), false, 40, &mut log);
        sound.update(&Kit::default(), false, 9000, &mut log);
        assert_eq!((log.take(), log.fades), (vec![], 1));
    }

    #[test]
    fn music_starts_over_after_its_delay() {
        let (mut sound, mut log) = (ZoneSound::new(1), Log::default());
        let kit = music(10, 0, 60.0, 0);
        sound.update(&kit, false, 0, &mut log);
        log.playing.clear();
        for now in [100_000, 130_000, 160_000] {
            sound.update(&kit, false, now, &mut log);
        }
        assert_eq!(log.take(), [10]);
        sound.update(&kit, false, 160_001, &mut log);
        assert_eq!(log.take(), [10]);
        // Other music does not wait for it.
        log.playing.clear();
        sound.update(&kit, false, 200_000, &mut log);
        sound.update(&music(20, 0, 60.0, 0), false, 200_010, &mut log);
        assert_eq!(log.take(), [20]);
    }

    #[test]
    fn an_event_that_plays_nothing_is_not_posted_every_frame() {
        let (mut sound, mut log) = (ZoneSound::new(1), Log::default());
        for now in (0..3000).step_by(10) {
            sound.update(&music(10, 0, 0.0, 0), false, now, &mut log);
            log.playing.clear();
        }
        assert_eq!(log.take(), [10, 10, 10]);
    }

    #[test]
    fn an_event_the_banks_have_nothing_of_stops_the_music_and_is_not_posted_again() {
        let (mut sound, mut log) = (ZoneSound::new(1), Log::default());
        sound.update(&music(10, 11, 0.0, 0), false, 0, &mut log);
        let cinematic = music(20, 11, 0.0, 1);
        sound.update(&cinematic, false, 1000, &mut log);
        assert_eq!(log.take(), [10, 11, 20]);
        sound.music.playing = Some(Handle::empty());
        log.playing.clear();
        for now in (1010..20_000).step_by(10) {
            sound.update(&cinematic, false, now, &mut log);
        }
        assert_eq!(log.take(), []);
        // The zone's music comes back after it.
        sound.update(&music(10, 11, 0.0, 0), false, 20_000, &mut log);
        assert_eq!(log.take(), [10]);
    }

    #[test]
    fn an_intro_comes_first_and_not_again_too_soon() {
        let (mut sound, mut log) = (ZoneSound::new(1), Log::default());
        let with_intro = Kit { intro: Some(9), intro_wait: Some(100.0), ..music(10, 0, 0.0, 0) };
        sound.update(&with_intro, false, 0, &mut log);
        sound.update(&with_intro, false, 5000, &mut log);
        assert_eq!(log.take(), [9]);
        log.playing.clear();
        sound.update(&with_intro, false, 10_000, &mut log);
        assert_eq!(log.take(), [10]);
        // Away and back within the wait: straight to the music.
        sound.update(&music(20, 0, 0.0, 0), false, 20_000, &mut log);
        sound.update(&with_intro, false, 30_000, &mut log);
        assert_eq!(log.take(), [20, 10]);
    }

    #[test]
    fn other_music_waits_for_the_intro_unless_it_overrides() {
        for (flags, at_once, later) in [(0, vec![], vec![20]), (1, vec![20], vec![])] {
            let (mut sound, mut log) = (ZoneSound::new(1), Log::default());
            let kit = Kit { intro: Some(9), ..music(10, 0, 0.0, 0) };
            let other = music(20, 0, 0.0, flags);
            sound.update(&kit, false, 0, &mut log);
            log.take();
            sound.update(&other, false, 100, &mut log);
            assert_eq!(log.take(), at_once);
            log.playing.remove(&9);
            sound.update(&other, false, 2000, &mut log);
            sound.update(&other, false, 2010, &mut log);
            assert_eq!(log.take(), later);
        }
    }

    #[test]
    fn ambience_follows_the_time_of_day() {
        let (mut sound, mut log) = (ZoneSound::new(1), Log::default());
        let kit = Kit { day: Some(1), night: Some(2), stop: Some(3), ..Kit::default() };
        sound.update(&kit, false, 0, &mut log);
        sound.update(&kit, true, 100, &mut log);
        assert_eq!(log.take(), [1, 3, 2]);
        // One that ends starts over five seconds after it started.
        log.playing.clear();
        for now in [1000, 5100, 5101, 5200] {
            sound.update(&kit, true, now, &mut log);
        }
        assert_eq!(log.take(), [2]);
        // The kit that takes over may say how to stop the one before.
        let other = Kit { day: Some(1), pre_stop: Some(4), ..Kit::default() };
        sound.update(&other, true, 5300, &mut log);
        assert_eq!(log.take(), [4]);
        sound.update(&other, false, 5400, &mut log);
        assert_eq!(log.take(), [1]);
    }
}
