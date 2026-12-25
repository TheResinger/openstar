//! Mix events in the states a calm Exile (or, with `dominion`, Dominion) player is in, and tell where they fall silent or end.
//!
//! Usage: cargo run --release -p openstar-audio --example check_music -- <Patch dir> <seconds> [dominion] <event name>...

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use openstar_audio::engine::RATE;
use openstar_audio::system::{load_engine, MediaLoader};
use openstar_audio::{hash_name, Codebooks, VfsAudioFiles};
use openstar_vfs::FileSystem;

/// Out of combat, no difficulty, and the faction (`SoundStates.tbl`).
const STATES: [(u32, u32); 2] = [(3_782_024_871, 1_133_636_385), (1_687_897_867, 1_820_468_361)];
const FACTION: u32 = 1_861_014_819;
const FACTIONS: [u32; 2] = [3_066_437_359, 1_204_206_225];

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("error")).init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [dir, seconds, names @ ..] = &args[..] else { panic!("usage: check_music <Patch dir> <seconds> <event>...") };
    let seconds: usize = seconds.parse().expect("seconds");
    let dominion = names.first().is_some_and(|n| n == "dominion");
    let names = &names[usize::from(dominion)..];
    let fs = Arc::new(FileSystem::mount(dir).expect("mount"));
    let exe = Codebooks::find_exe(fs.root());
    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..6 {
            scope.spawn(|| {
                let files = VfsAudioFiles::new(Arc::clone(&fs));
                while let Some(name) = names.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let mut engine = load_engine(&files, exe.as_deref(), 7);
                    let mut loader = MediaLoader::new(&files);
                    STATES.iter().for_each(|(group, state)| engine.set_state(*group, *state));
                    engine.set_state(FACTION, FACTIONS[usize::from(dominion)]);
                    engine.post(hash_name(name), 1);
                    let (mut quiet, mut gaps, mut ended) = (0, Vec::new(), None);
                    for second in 0..seconds {
                        let mut loudest = 0.0f32;
                        for _ in 0..RATE as usize / 512 {
                            for media in engine.take_requests() {
                                engine.supply(media, loader.load(media));
                            }
                            let mut out = [0.0; 1024];
                            engine.render(&mut out);
                            loudest = out.iter().fold(loudest, |l, v| l.max(v.abs()));
                        }
                        quiet = if loudest < 0.001 { quiet + 1 } else { 0 };
                        match quiet {
                            0 => {}
                            1 => gaps.push((second, second)),
                            _ => gaps.last_mut().expect("a gap").1 = second,
                        }
                        if !engine.is_playing(1) {
                            ended = Some(second);
                            break;
                        }
                    }
                    gaps.retain(|(a, b)| b - a >= 5);
                    println!("{name}: ended {ended:?}, silent {gaps:?}");
                }
            });
        }
    });
}
