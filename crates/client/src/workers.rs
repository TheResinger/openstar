//! A few threads kept for the parts of a frame that split into pieces independent of one another: posing the units and
//! the props' models (`scene/world_view.rs`).
//!
//! They are kept because starting a thread takes longer than most of these pieces: spawned anew each frame, five
//! threads cost about as much as the posing they took over.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock, PoisonError, TryLockError};

/// The most threads that work on one frame's pieces, the caller's own among them. With 8 on a processor of 8 cores the
/// rest of the frame, which this thread does alone, took up to 1.4 times as long.
const MOST: usize = 6;

/// How many threads to share work between, the caller's own among them: all but one of the machine's, up to [`MOST`].
pub fn available() -> usize {
    static COUNT: OnceLock<usize> = OnceLock::new();
    *COUNT.get_or_init(|| std::thread::available_parallelism().map_or(1, |n| n.get().saturating_sub(1)).clamp(1, MOST))
}

/// What the threads are to call, with each number under `count` once. The references are the caller's, who does not
/// leave [`run`] while a thread is inside.
#[derive(Clone, Copy)]
struct Job {
    call: &'static (dyn Fn(usize) + Sync),
    next: &'static AtomicUsize,
    count: usize,
}

impl Job {
    /// Take numbers until there are none left.
    fn work(&self) {
        loop {
            let i = self.next.fetch_add(1, Ordering::Relaxed);
            if i >= self.count {
                return;
            }
            (self.call)(i);
        }
    }
}

#[derive(Default)]
struct State {
    job: Option<Job>,
    /// How many more threads may join the job, and how many are at it.
    seats: usize,
    inside: usize,
    /// Whether one of them panicked at it.
    panicked: bool,
    /// How many threads there are.
    threads: usize,
}

#[derive(Default)]
struct Pool {
    state: Mutex<State>,
    /// There is a job with seats.
    wake: Condvar,
    /// The last thread has left the job.
    left: Condvar,
    /// Held by the caller whose job is running.
    busy: Mutex<()>,
}

fn pool() -> &'static Pool {
    static POOL: OnceLock<Pool> = OnceLock::new();
    POOL.get_or_init(Pool::default)
}

impl Pool {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What each thread does for as long as the client runs.
    fn serve(&self) {
        let mut state = self.state();
        loop {
            let job = match state.job.filter(|_| state.seats > 0) {
                Some(job) => job,
                None => {
                    state = self.wake.wait(state).unwrap_or_else(PoisonError::into_inner);
                    continue;
                }
            };
            state.seats -= 1;
            state.inside += 1;
            drop(state);
            let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job.work()));
            state = self.state();
            state.panicked |= done.is_err();
            state.inside -= 1;
            if state.inside == 0 {
                self.left.notify_all();
            }
        }
    }
}

/// Takes the job back and waits for the threads still at it, however the caller leaves.
struct Closing(&'static Pool);

impl Drop for Closing {
    fn drop(&mut self) {
        let mut state = self.0.state();
        (state.job, state.seats) = (None, 0);
        while state.inside > 0 {
            state = self.0.left.wait(state).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

/// Call `f` with each number under `count` once, on up to `threads` threads, the caller's among them. Returns once all
/// are done. The lowest numbers are taken first, so the largest pieces should have them.
pub fn run(count: usize, threads: usize, f: &(dyn Fn(usize) + Sync)) {
    let helpers = threads.min(count).saturating_sub(1);
    let pool = pool();
    // Another job is running, this one inside it perhaps: do this one here.
    let busy = match pool.busy.try_lock() {
        _ if helpers == 0 => None,
        Ok(guard) => Some(guard),
        Err(TryLockError::Poisoned(e)) => Some(e.into_inner()),
        Err(TryLockError::WouldBlock) => None,
    };
    let Some(_busy) = busy else {
        (0..count).for_each(f);
        return;
    };
    let next = AtomicUsize::new(0);
    // SAFETY: the job is only reached through the pool's state, and `Closing` takes it out and waits for every thread
    // that has it before `f` and `next` go, also when `f` panics here.
    let job = unsafe {
        Job {
            call: std::mem::transmute::<&(dyn Fn(usize) + Sync), &'static (dyn Fn(usize) + Sync)>(f),
            next: std::mem::transmute::<&AtomicUsize, &'static AtomicUsize>(&next),
            count,
        }
    };
    let closing = Closing(pool);
    {
        let mut state = pool.state();
        while state.threads < helpers {
            let name = format!("frame-{}", state.threads);
            if let Err(e) = std::thread::Builder::new().name(name).spawn(move || pool.serve()) {
                log::warn!("workers: {e}");
                break;
            }
            state.threads += 1;
        }
        (state.job, state.seats, state.panicked) = (Some(job), helpers, false);
    }
    for _ in 0..helpers {
        pool.wake.notify_one();
    }
    job.work();
    drop(closing);
    assert!(!pool.state().panicked, "a frame thread panicked");
}

/// Call `f` on each of `items`, on up to `threads` threads ([`run`]).
pub fn for_each<T: Send>(items: &mut [T], threads: usize, f: impl Fn(&mut T) + Sync) {
    struct Items<T>(*mut T);
    // SAFETY: each thread only takes the items whose numbers it was given.
    unsafe impl<T: Send> Sync for Items<T> {}
    impl<T> Items<T> {
        fn at(&self, i: usize) -> *mut T {
            unsafe { self.0.add(i) }
        }
    }
    let (count, all) = (items.len(), Items(items.as_mut_ptr()));
    // SAFETY: `run` gives each number under `count` once, so no two calls have the same item.
    run(count, threads, &|i| f(unsafe { &mut *all.at(i) }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_is_done_once_whatever_the_threads() {
        for threads in [1, 2, 8, 64] {
            for count in [0, 1, 3, 1000] {
                let mut items: Vec<u32> = vec![0; count];
                for_each(&mut items, threads, |i| *i += 1);
                assert!(items.iter().all(|&i| i == 1), "{count} on {threads}");
            }
        }
    }

    #[test]
    fn a_job_inside_a_job_is_done_by_its_own_thread() {
        let mut items = vec![vec![0u32; 50]; 20];
        for_each(&mut items, 4, |inner| for_each(inner, 4, |i| *i += 1));
        assert!(items.iter().flatten().all(|&i| i == 1));
    }

    #[test]
    fn a_panic_reaches_the_caller_and_the_threads_go_on() {
        let failed = std::panic::catch_unwind(|| run(64, 4, &|i| assert!(i != 63)));
        assert!(failed.is_err());
        let mut items = vec![0u32; 100];
        for_each(&mut items, 4, |i| *i += 1);
        assert!(items.iter().all(|&i| i == 1));
    }
}
