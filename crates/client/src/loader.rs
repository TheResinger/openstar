//! Background costume loading for the character-select stage.
//!
//! Assembling a costume is pure CPU work over the VFS: LZMA-decompressing the
//! body `.m3` (~20 MB), decoding the skin `.tex` crops, and compositing the atlas.
//! That costs ~0.75 s per character in release (far more in debug), which used to
//! freeze the window on every selection. A worker thread now does it, and results
//! are cached per character, so only the cheap GPU upload (~20 ms) stays on the
//! render thread, and switching back to a loaded character is instant.
//!
//! The whole roster is prefetched in the background (selected character first),
//! so by the time the user clicks another character it is usually ready.
//!
//! A cache entry is keyed by character id but only valid while the stored
//! [`Character`] equals the roster's: a refreshed roster with changed appearance
//! is reloaded automatically.

use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};

use openstar_net::Character;
use openstar_vfs::FileSystem;

use crate::costume::{self, Costume};

/// The job queue shared with the worker.
#[derive(Default)]
struct Queue {
    jobs: VecDeque<Character>,
    shutdown: bool,
}

struct Shared {
    queue: Mutex<Queue>,
    wake: Condvar,
}

/// A finished job: the character it was built for (to detect staleness) and
/// the costume, or `None` if its body couldn't be resolved.
struct Done {
    ch: Character,
    costume: Option<Costume>,
}

enum State {
    Pending,
    Ready(Option<Box<Costume>>),
}

struct Entry {
    ch: Character,
    state: State,
}

/// What [`CostumeLoader::get`] knows about a character.
pub enum Lookup<'a> {
    /// Assembled and ready to upload.
    Ready(&'a Costume),
    /// Assembly finished but produced nothing (no body model for this race/sex).
    Failed,
    /// Not requested yet, or still being assembled.
    Loading,
}

pub struct CostumeLoader {
    shared: Arc<Shared>,
    results: Receiver<Done>,
    entries: HashMap<u64, Entry>,
}

impl CostumeLoader {
    /// Start the worker thread over `fs`.
    pub fn new(fs: Arc<FileSystem>) -> Self {
        let shared = Arc::new(Shared {
            queue: Mutex::new(Queue::default()),
            wake: Condvar::new(),
        });
        let (tx, results) = mpsc::channel();
        let worker_shared = shared.clone();
        std::thread::Builder::new()
            .name("costume-loader".into())
            .spawn(move || worker(fs, worker_shared, tx))
            .expect("spawn costume loader thread");
        CostumeLoader { shared, results, entries: HashMap::new() }
    }

    /// Collect finished jobs. Call once per frame before [`get`](Self::get).
    pub fn poll(&mut self) {
        while let Ok(done) = self.results.try_recv() {
            // Drop results for characters that left the roster or changed since
            // they were queued.
            if let Some(entry) = self.entries.get_mut(&done.ch.id) {
                if entry.ch == done.ch {
                    entry.state = State::Ready(done.costume.map(Box::new));
                }
            }
        }
    }

    /// Ask for `ch`'s costume. A no-op if it is already cached or queued, except
    /// that `urgent` moves a still-queued job to the front of the line.
    pub fn request(&mut self, ch: &Character, urgent: bool) {
        if let Some(entry) = self.entries.get(&ch.id) {
            if entry.ch == *ch {
                if urgent && matches!(entry.state, State::Pending) {
                    self.promote(ch.id);
                }
                return;
            }
            // Same id, different data: drop the stale job (if still queued) so
            // the worker doesn't build an outdated costume.
            self.unqueue(ch.id);
        }
        self.entries.insert(ch.id, Entry { ch: ch.clone(), state: State::Pending });
        let mut q = self.shared.queue.lock().unwrap();
        if urgent {
            q.jobs.push_front(ch.clone());
        } else {
            q.jobs.push_back(ch.clone());
        }
        self.shared.wake.notify_one();
    }

    /// The state of `ch`'s costume.
    pub fn get(&self, ch: &Character) -> Lookup<'_> {
        match self.entries.get(&ch.id) {
            Some(Entry { ch: cached, state: State::Ready(c) }) if cached == ch => match c {
                Some(costume) => Lookup::Ready(costume),
                None => Lookup::Failed,
            },
            _ => Lookup::Loading,
        }
    }

    /// Forget characters that are no longer in `roster` (freeing their cached
    /// costumes) and cancel their queued jobs. An empty roster clears everything.
    pub fn retain_roster(&mut self, roster: &[Character]) {
        if self.entries.len() == roster.len()
            && roster.iter().all(|c| self.entries.contains_key(&c.id))
        {
            return; // fast path: nothing to drop
        }
        let gone: Vec<u64> = self
            .entries
            .keys()
            .copied()
            .filter(|id| !roster.iter().any(|c| c.id == *id))
            .collect();
        for id in gone {
            self.entries.remove(&id);
            self.unqueue(id);
        }
    }

    fn promote(&self, id: u64) {
        let mut q = self.shared.queue.lock().unwrap();
        if let Some(pos) = q.jobs.iter().position(|c| c.id == id) {
            if let Some(job) = q.jobs.remove(pos) {
                q.jobs.push_front(job);
            }
        }
    }

    fn unqueue(&self, id: u64) {
        self.shared.queue.lock().unwrap().jobs.retain(|c| c.id != id);
    }
}

impl Drop for CostumeLoader {
    fn drop(&mut self) {
        // Signal and detach: a job mid-assembly finishes on its own, and joining
        // would stall shutdown by up to one costume load.
        let mut q = self.shared.queue.lock().unwrap();
        q.shutdown = true;
        q.jobs.clear();
        self.shared.wake.notify_all();
    }
}

fn worker(fs: Arc<FileSystem>, shared: Arc<Shared>, tx: Sender<Done>) {
    loop {
        let ch = {
            let mut q = shared.queue.lock().unwrap();
            loop {
                if q.shutdown {
                    return;
                }
                if let Some(ch) = q.jobs.pop_front() {
                    break ch;
                }
                q = shared.wake.wait(q).unwrap();
            }
        };
        let t = std::time::Instant::now();
        let costume = costume::assemble(&fs, &ch);
        log::debug!("costume for character {} assembled in {:?}", ch.id, t.elapsed());
        if tx.send(Done { ch, costume }).is_err() {
            return; // loader dropped
        }
    }
}
