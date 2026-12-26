//! Which sounds may play at once (`spec/rules/audio.md` §3.1, "Voice limits"). Each sound is under the limit of the
//! objects above it, counted on its game object or everywhere, and under that of its buses, counted everywhere.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Weak};

use crate::engine::World;
use crate::hirc::{property, Node, VoiceLimit};

/// The limit that counts for a sound: its node or bus, and the game object it is counted on.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Limit {
    node: u32,
    object: Option<u64>,
    rule: VoiceLimit,
}

const HEARD: u8 = 0;
/// Past a limit that keeps such a one running unheard.
const SILENT: u8 = 1;
/// Past one that ends it.
const ENDED: u8 = 2;
/// Fading out by a stop of its own.
const STOPPING: u8 = 3;

/// A sound that was let in, kept by its voice for as long as that plays.
#[derive(Debug)]
pub(crate) struct Admitted {
    limits: [Option<Limit>; 2],
    priority: f32,
    state: AtomicU8,
}

impl Admitted {
    fn is(&self, state: u8) -> bool {
        self.state.load(Ordering::Relaxed) == state
    }

    fn set(&self, state: u8) {
        self.state.store(state, Ordering::Relaxed);
    }

    pub fn is_silent(&self) -> bool {
        self.is(SILENT)
    }

    /// Whether another sound took its place.
    pub fn is_ended(&self) -> bool {
        self.is(ENDED)
    }

    /// It fades out by a stop, and makes room.
    ///
    /// **PROVISIONAL**: that the client does not count such a one either was not read.
    pub fn stopping(&self) {
        if self.is(HEARD) {
            self.set(STOPPING);
        }
    }
}

/// The sounds playing, oldest first.
#[derive(Default)]
pub(crate) struct Admissions(Vec<Weak<Admitted>>);

impl Admissions {
    fn all(&self) -> impl Iterator<Item = Arc<Admitted>> + '_ {
        self.0.iter().filter_map(Weak::upgrade)
    }

    fn under(&self, limit: &Limit) -> Vec<Arc<Admitted>> {
        self.all().filter(|a| a.is(HEARD) && a.limits.iter().flatten().any(|l| l == limit)).collect()
    }

    /// Let a sound in, `None` when a limit refuses it (`FUN_14084eef0`, `FUN_14085ac00`, `FUN_140843fb0`): with the most
    /// playing, the one of the lowest priority goes; among equals the limit says whether that is the new one or the oldest.
    fn admit(&mut self, limits: [Option<Limit>; 2], priority: f32) -> Option<Arc<Admitted>> {
        self.0.retain(|a| a.strong_count() > 0);
        let mut state = HEARD;
        for limit in limits.iter().flatten() {
            let counted = self.under(limit);
            if counted.len() < usize::from(limit.rule.most) {
                continue;
            }
            let Some(lowest) = counted.iter().min_by(|a, b| a.priority.total_cmp(&b.priority)) else { continue };
            if priority < lowest.priority || priority == lowest.priority && limit.rule.drops_newest {
                if !limit.rule.keeps_silent {
                    return None;
                }
                state = SILENT;
                break;
            }
            lowest.set(if limit.rule.keeps_silent { SILENT } else { ENDED });
        }
        let admitted = Arc::new(Admitted { limits, priority, state: AtomicU8::new(state) });
        self.0.push(Arc::downgrade(&admitted));
        Some(admitted)
    }

    /// Let those that went silent be heard again where there is room (`FUN_140851f80` counts them back in).
    pub fn wake(&self) {
        for silent in self.all().filter(|a| a.is(SILENT)) {
            let room = |limit: &Limit| self.under(limit).len() < usize::from(limit.rule.most);
            if silent.limits.iter().flatten().all(room) {
                silent.set(HEARD);
            }
        }
    }
}

impl World {
    /// The nearest object with a limit of its own, else the topmost, of those from `first` up.
    fn limit<'a>(mut nodes: impl Iterator<Item = (u32, &'a Node)>, object: u64) -> Option<Limit> {
        let mut found = None;
        for (id, node) in nodes.by_ref() {
            found = Some((id, node.limit));
            if node.limit.own {
                break;
            }
        }
        let (node, rule) = found.filter(|(_, rule)| rule.most != 0)?;
        Some(Limit { node, object: (!rule.everywhere).then_some(object), rule })
    }

    /// The priority of a sound, 0 to 100: that of the nearest object with its own, else of the topmost, 50 where none is
    /// given. **PROVISIONAL**: what the distance takes off it is left out.
    fn priority(&self, id: u32) -> f32 {
        let mut nodes = self.objects_above(id).peekable();
        while let Some((_, node)) = nodes.next() {
            if node.own_priority || nodes.peek().is_none() {
                return node.properties.float(property::PRIORITY).unwrap_or(50.0);
            }
        }
        50.0
    }

    /// Let the sound `id` start on the game object at hand, `None` when it may not.
    pub fn admit(&mut self, id: u32) -> Option<Arc<Admitted>> {
        let object = self.current();
        let limits = [World::limit(self.objects_above(id), object), World::limit(self.buses_above(id), object)];
        let priority = self.priority(id);
        self.admissions.admit(limits, priority)
    }
}
