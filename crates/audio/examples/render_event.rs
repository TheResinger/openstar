//! Play an event into a WAV file, or (with no file) on the sound device.
//!
//! Usage: cargo run --release -p openstar-audio --example render_event -- <Patch dir> <event name or hash> [<seconds>]
//!        [<out.wav>] [<second>:<state event> ...]
//!
//! State events (`Set_State_Zone_Mood_02`) are posted as the file gets to their second, to hear music change over.
//!
//! It prints how loud each second came out. Write rendered sounds outside the repository: they are game assets.

use std::sync::Arc;

use openstar_audio::engine::RATE;
use openstar_audio::system::{load_engine, MediaLoader};
use openstar_audio::{hash_name, AudioSystem, Codebooks, VfsAudioFiles};
use openstar_vfs::FileSystem;

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [dir, event, rest @ ..] = &args[..] else {
        panic!("usage: render_event <Patch dir> <event name or hash> [<seconds>] [<out.wav>]");
    };
    let event = event.parse().unwrap_or_else(|_| hash_name(event));
    let seconds: usize = rest.first().map_or(10, |s| s.parse().expect("seconds"));
    let files = Arc::new(FileSystem::mount(dir).expect("mount"));
    let exe = Codebooks::find_exe(dir.as_ref());
    let Some(out) = rest.get(1) else {
        let system = AudioSystem::start(move || VfsAudioFiles::new(files), exe).expect("threads");
        system.post(event, 0);
        std::thread::sleep(std::time::Duration::from_secs(seconds as u64));
        return;
    };

    let files = VfsAudioFiles::new(files);
    let mut engine = load_engine(&files, exe.as_deref(), 1);
    let mut loader = MediaLoader::new(&files);
    assert!(engine.post(event, 0), "no event {event}");
    let mut samples = vec![0.0f32; seconds * RATE as usize * 2];
    let start = std::time::Instant::now();
    let mut slowest = 0.0f32;
    let mut changes: Vec<(usize, u32)> = (rest.iter().skip(2))
        .map(|s| s.split_once(':').expect("<second>:<state event>"))
        .map(|(second, name)| (second.parse().expect("a second"), hash_name(name)))
        .collect();
    for (i, chunk) in samples.chunks_mut(512).enumerate() {
        changes.retain(|(second, event)| {
            let due = i * 256 >= second * RATE as usize;
            if due {
                assert!(engine.post(*event, 0), "no event {event}");
            }
            !due
        });
        for media in engine.take_requests() {
            log::info!("media {} of bank {}", media.id, media.bank);
            engine.supply(media, loader.load(media));
        }
        let start = std::time::Instant::now();
        engine.render(chunk);
        slowest = slowest.max(start.elapsed().as_secs_f32());
    }
    println!(
        "{seconds} s mixed in {:.2} s, the slowest 5.3 ms in {:.2} ms; still playing: {}",
        start.elapsed().as_secs_f32(),
        slowest * 1000.0,
        engine.is_playing(0)
    );
    for (second, s) in samples.chunks(RATE as usize * 2).enumerate() {
        let rms = (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt();
        let peak = s.iter().fold(0.0f32, |p, v| p.max(v.abs()));
        println!("{second:4} s: rms {rms:.4} peak {peak:.4}");
    }

    let size = samples.len() as u32 * 2;
    let mut wav = b"RIFF".to_vec();
    wav.extend((36 + size).to_le_bytes());
    wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    wav.extend(RATE.to_le_bytes());
    wav.extend((RATE * 4).to_le_bytes());
    wav.extend(b"\x04\0\x10\0data");
    wav.extend(size.to_le_bytes());
    wav.extend(samples.iter().flat_map(|v| ((v * 32767.0) as i16).to_le_bytes()));
    std::fs::write(out, wav).expect("write");
}
