//! What happens when the device's memory runs out, and how long what nothing uses is kept in it.
//!
//! Every allocation of the client's own goes through [`allocate`], whose failure is a [`NoMemory`]. A failure is noted
//! ([`take_shortage`]): the world then lets go of all it keeps for later and asks once more for what could not be made
//! (`scene/evict.rs`). What fails again is gone without until it is next asked for anew. A picture of the UI is tried
//! again after a while (`ui_render.rs`). Nothing of it ends the client.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::Result;
use gpu_allocator::vulkan::{Allocation, AllocationCreateDesc, Allocator};
use gpu_allocator::{AllocationError, MemoryLocation};

/// An allocation failed for want of memory: of what it was for.
#[derive(Debug)]
pub struct NoMemory(pub String);

impl std::fmt::Display for NoMemory {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "no GPU memory for {}", self.0)
    }
}

impl std::error::Error for NoMemory {}

/// Whether `e` is for want of memory.
pub fn is_shortage(e: &anyhow::Error) -> bool {
    let result = e.downcast_ref::<ash::vk::Result>();
    e.is::<NoMemory>() || result.is_some_and(|&r| r == ash::vk::Result::ERROR_OUT_OF_DEVICE_MEMORY)
}

/// Memory as `desc` says, for something the picture can do without. Past the client's share of the device ([`set_room`])
/// it is refused as if there were none: Windows gives out more than the card has, moves what does not fit to and fro
/// between it and the host, and can lose the driver over it when several programs do so.
pub fn allocate(allocator: &Mutex<Allocator>, desc: &AllocationCreateDesc) -> Result<Allocation> {
    if desc.location == MemoryLocation::GpuOnly && !take_room(desc.requirements.size) {
        SHORT.store(true, Ordering::Relaxed);
        return Err(NoMemory(desc.name.to_string()).into());
    }
    allocate_needed(allocator, desc)
}

/// The same for what no frame can be drawn without, such as the scene's targets, whatever is left.
pub fn allocate_needed(allocator: &Mutex<Allocator>, desc: &AllocationCreateDesc) -> Result<Allocation> {
    allocator.lock().unwrap().allocate(desc).map_err(|e| match e {
        AllocationError::OutOfMemory => {
            SHORT.store(true, Ordering::Relaxed);
            NoMemory(desc.name.to_string()).into()
        }
        e => anyhow::anyhow!("allocate {}: {e}", desc.name),
    })
}

/// The bytes [`allocate`] may still give out.
static ROOM: AtomicI64 = AtomicI64::new(i64::MAX);

/// How much of its budget the client takes at most.
const SHARE: f64 = 0.9;

/// Say how much of the device's memory the client has (`taken`), `spare` of it in blocks the allocator does not use, and may
/// have (`budget`), which changes with what other programs take: a few times a second.
pub fn set_room(taken: u64, spare: u64, budget: u64) {
    ROOM.store(room(taken, spare, budget), Ordering::Relaxed);
}

/// Half of what is spare counts as room: the rest is taken to be in pieces too small for what is to come.
fn room(taken: u64, spare: u64, budget: u64) -> i64 {
    (budget as f64 * SHARE) as i64 - taken as i64 + spare as i64 / 2
}

/// Take `size` of the room there is, `false` where there is not so much.
fn take_room(size: u64) -> bool {
    let size = size as i64;
    ROOM.try_update(Ordering::Relaxed, Ordering::Relaxed, |room| (room >= size).then(|| room - size)).is_ok()
}

static SHORT: AtomicBool = AtomicBool::new(false);

/// Whether an allocation has failed for want of memory since this was last asked.
pub fn take_shortage() -> bool {
    SHORT.swap(false, Ordering::Relaxed)
}

/// How often the log says again that a kind of thing goes without memory.
const SAY_AGAIN: Duration = Duration::from_secs(60);

/// What the log has said of the shortage, by kind of thing.
#[derive(Default)]
struct Said(Vec<(&'static str, Instant, usize)>);

impl Said {
    /// Whether to say at `now` that a thing of `kind` goes without: how many did unsaid since the last time.
    fn say(&mut self, kind: &'static str, now: Instant) -> Option<usize> {
        match self.0.iter_mut().find(|s| s.0 == kind) {
            Some((_, at, unsaid)) if now.duration_since(*at) < SAY_AGAIN => {
                *unsaid += 1;
                None
            }
            Some((_, at, unsaid)) => {
                *at = now;
                Some(std::mem::take(unsaid))
            }
            None => {
                self.0.push((kind, now, 0));
                Some(0)
            }
        }
    }
}

static SAID: Mutex<Said> = Mutex::new(Said(Vec::new()));

/// Log that `what`, a thing of `kind`, could not be made: for want of memory once a minute and kind.
pub fn log_failure(kind: &'static str, what: &str, e: &anyhow::Error) {
    if !is_shortage(e) {
        log::warn!("{kind} {what}: {e}");
        return;
    }
    match SAID.lock().unwrap().say(kind, Instant::now()) {
        Some(0) => log::warn!("{kind} {what}: {e}; others go without a word for a minute"),
        Some(more) => log::warn!("{kind} {what}: {e}, and {more} others in the last minute"),
        None => log::debug!("{kind} {what}: {e}"),
    }
}

/// How long the world keeps what nothing uses any more, in seconds, with `used` of the client's budget taken: a while,
/// as the player may come back to it, but none of it once there may be too little for the next place.
pub fn keep_seconds(used: f32) -> f32 {
    match used {
        u if u < 0.35 => 60.0,
        u if u < 0.5 => 10.0,
        _ => 0.0,
    }
}

/// When each of the things kept was last in use, by key.
#[derive(Default)]
pub struct LastUse<K>(HashMap<K, f32>);

impl<K: Hash + Eq + Clone> LastUse<K> {
    /// Those of the things `held` that nothing has used for `keep` seconds, `used` being in use at `now`. One that nothing
    /// has used yet counts from when it is first seen here.
    pub fn stale(&mut self, held: impl IntoIterator<Item = K>, used: &HashSet<K>, now: f32, keep: f32) -> Vec<K> {
        let before = std::mem::take(&mut self.0);
        let mut stale = Vec::new();
        for key in held {
            let at = if used.contains(&key) { now } else { before.get(&key).copied().unwrap_or(now) };
            if !used.contains(&key) && now - at >= keep {
                stale.push(key);
            } else {
                self.0.insert(key, at);
            }
        }
        stale
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_nothing_uses_goes_after_a_while() {
        let mut last = LastUse::default();
        let used = |keys: &[&'static str]| keys.iter().copied().collect::<HashSet<_>>();
        assert!(last.stale(["a", "b"], &used(&["a", "b"]), 0.0, 60.0).is_empty());
        // One that has not been used yet has its time too.
        assert!(last.stale(["a", "b", "c"], &used(&["a"]), 50.0, 60.0).is_empty());
        assert_eq!(last.stale(["a", "b", "c"], &used(&["a"]), 60.0, 60.0), ["b"]);
        // Used again, it starts anew.
        assert!(last.stale(["a", "c"], &used(&["c"]), 100.0, 60.0).is_empty());
        assert!(last.stale(["a", "c"], &used(&[]), 119.0, 60.0).is_empty());
        assert_eq!(last.stale(["a", "c"], &used(&["c"]), 120.0, 60.0), ["a"]);
        // Without room nothing unused stays, and what is in use does.
        assert_eq!(last.stale(["c", "d", "e"], &used(&["e"]), 121.0, 0.0), ["c", "d"]);
    }

    #[test]
    fn less_is_kept_the_fuller_the_device() {
        assert_eq!([0.2, 0.4, 0.6].map(keep_seconds), [60.0, 10.0, 0.0]);
    }

    #[test]
    fn a_tenth_of_the_budget_is_left() {
        assert_eq!((room(0, 0, 1000), room(850, 0, 1000), room(950, 0, 1000)), (900, 50, -50));
        // Room comes back as things go, though their blocks stay.
        assert_eq!(room(950, 400, 1000), 150);
    }

    #[test]
    fn a_shortage_is_said_once_a_kind_and_minute() {
        let mut said = Said::default();
        let start = Instant::now();
        assert_eq!((said.say("figure", start), said.say("model", start)), (Some(0), Some(0)));
        assert_eq!((said.say("figure", start), said.say("figure", start + SAY_AGAIN / 2)), (None, None));
        assert_eq!(said.say("figure", start + SAY_AGAIN), Some(2));
        assert_eq!(said.say("figure", start + SAY_AGAIN), None);
    }

    #[test]
    fn a_shortage_is_told_from_other_failures() {
        use anyhow::Context;
        let short: anyhow::Error = NoMemory("skin.atlas".into()).into();
        assert!(is_shortage(&short) && is_shortage(&short.context("a figure")));
        assert!(!is_shortage(&anyhow::anyhow!("no mounted data")));
        let vulkan: Result<(), _> = Err(ash::vk::Result::ERROR_OUT_OF_DEVICE_MEMORY);
        assert!(is_shortage(&vulkan.context("a pool").unwrap_err()));
    }
}
