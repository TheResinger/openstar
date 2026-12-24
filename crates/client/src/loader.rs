//! Background costume loading for the PreGame stage and the player's own figure.
//!
//! Assembling a costume is pure CPU work over the VFS: LZMA-decompressing the
//! body `.m3` (~20 MB), decoding the skin `.tex` crops, and compositing the atlas.
//! That costs ~0.75 s per figure in release (far more in debug), so worker threads do it, and only the GPU upload
//! (~20 ms) stays on the render thread.
//!
//! A costume is kept by what it is of ([`Appearance`]) for as long as [`CostumeLoader::retain`] is told it is wanted:
//! the whole roster on character select, so that switching back to a character is instant, and whatever the stage's
//! actors are to wear until the scene has it.

use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};

use openstar_vfs::FileSystem;

use crate::costume::{self, Appearance, Costume};

/// How many costumes are assembled at once: the character creation's line-up has fifteen.
const WORKERS: usize = 4;

/// The job queue shared with the workers.
#[derive(Default)]
struct Queue {
    jobs: VecDeque<Appearance>,
    shutdown: bool,
}

struct Shared {
    queue: Mutex<Queue>,
    wake: Condvar,
}

/// A finished job: the costume, or `None` if its body couldn't be resolved.
struct Done {
    of: Appearance,
    costume: Option<Costume>,
}

enum State {
    Pending,
    Ready(Option<Box<Costume>>),
}

/// What [`CostumeLoader::get`] knows about a costume.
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
    entries: HashMap<Appearance, State>,
}

impl CostumeLoader {
    /// Start the worker threads over `fs`.
    pub fn new(fs: Arc<FileSystem>) -> Self {
        let shared = Arc::new(Shared {
            queue: Mutex::new(Queue::default()),
            wake: Condvar::new(),
        });
        let (tx, results) = mpsc::channel();
        for _ in 0..WORKERS {
            let (fs, shared, tx) = (Arc::clone(&fs), Arc::clone(&shared), tx.clone());
            std::thread::Builder::new()
                .name("costume-loader".into())
                .spawn(move || worker(&fs, &shared, &tx))
                .expect("spawn costume loader thread");
        }
        CostumeLoader { shared, results, entries: HashMap::new() }
    }

    /// Collect finished jobs. Call once per frame before [`get`](Self::get).
    pub fn poll(&mut self) {
        while let Ok(done) = self.results.try_recv() {
            // Drop the ones no longer wanted.
            if let Some(state) = self.entries.get_mut(&done.of) {
                *state = State::Ready(done.costume.map(Box::new));
            }
        }
    }

    /// Ask for a costume. A no-op if it is already there or queued, except
    /// that `urgent` moves a still-queued job to the front of the line.
    pub fn request(&mut self, of: &Appearance, urgent: bool) {
        match self.entries.get(of) {
            Some(State::Ready(_)) => return,
            Some(State::Pending) if !urgent => return,
            Some(State::Pending) => {
                let mut q = self.shared.queue.lock().unwrap();
                if let Some(job) = q.jobs.iter().position(|j| j == of).and_then(|at| q.jobs.remove(at)) {
                    q.jobs.push_front(job);
                }
                return;
            }
            None => {}
        }
        self.entries.insert(of.clone(), State::Pending);
        let mut q = self.shared.queue.lock().unwrap();
        if urgent {
            q.jobs.push_front(of.clone());
        } else {
            q.jobs.push_back(of.clone());
        }
        self.shared.wake.notify_one();
    }

    /// The state of a costume.
    pub fn get(&self, of: &Appearance) -> Lookup<'_> {
        match self.entries.get(of) {
            Some(State::Ready(Some(costume))) => Lookup::Ready(costume),
            Some(State::Ready(None)) => Lookup::Failed,
            _ => Lookup::Loading,
        }
    }

    /// Forget the costumes that are not `wanted` any more, and cancel their queued jobs.
    pub fn retain(&mut self, wanted: impl Fn(&Appearance) -> bool) {
        let before = self.entries.len();
        self.entries.retain(|of, _| wanted(of));
        if self.entries.len() != before {
            self.shared.queue.lock().unwrap().jobs.retain(|of| wanted(of));
        }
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

fn worker(fs: &FileSystem, shared: &Shared, tx: &Sender<Done>) {
    loop {
        let of = {
            let mut q = shared.queue.lock().unwrap();
            loop {
                if q.shutdown {
                    return;
                }
                if let Some(of) = q.jobs.pop_front() {
                    break of;
                }
                q = shared.wake.wait(q).unwrap();
            }
        };
        let t = std::time::Instant::now();
        let costume = costume::assemble_appearance(fs, &of);
        log::debug!("costume for race {} sex {} assembled in {:?}", of.race, of.sex, t.elapsed());
        if tx.send(Done { of, costume }).is_err() {
            return; // loader dropped
        }
    }
}
