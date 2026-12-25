//! What a model's sequences sound like: the single sounds and the loops of each, by `SoundEvent.tbl` id.
//!
//! Usage: cargo run --release -p openstar-vfs --example m3_sounds -- <Patch dir> <vfs path or all>
//!
//! `all` reads every model and counts those with sounds and those that could not be read.

use openstar_vfs::m3::Model;
use openstar_vfs::FileSystem;

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    let mut args = std::env::args().skip(1);
    let (Some(dir), Some(path)) = (args.next(), args.next()) else { panic!("usage: m3_sounds <Patch dir> <path|all>") };
    let fs = FileSystem::mount(&dir).expect("mount");
    if path != "all" {
        let model = Model::parse(&fs.read(&path).expect("read")).expect("parse");
        for a in &model.animations {
            let within = |t: u32| (a.start_ms..=a.end_ms).contains(&t);
            println!("sequence {} ({}..{} ms)", a.sequence_id, a.start_ms, a.end_ms);
            for cue in model.sounds.cues.iter().filter(|c| within(c.time_ms)) {
                println!("    {} ms: event {}", cue.time_ms - a.start_ms, cue.event);
            }
            for l in model.sounds.loops.iter().filter(|l| l.is_on((a.start_ms + a.end_ms) as f32 / 2.0)) {
                println!("    loop {} until {}", l.start, l.stop);
            }
        }
        return;
    }
    let (mut models, mut cues, mut loops) = (0, 0, 0);
    for archive in fs.archives() {
        for (path, _) in archive.walk().iter().filter(|(path, _)| path.to_ascii_lowercase().ends_with(".m3")) {
            let Ok(bytes) = fs.read(&format!("{}://{path}", archive.name())) else { continue };
            let Ok(model) = Model::parse(&bytes) else { continue };
            models += 1;
            cues += usize::from(!model.sounds.cues.is_empty());
            loops += usize::from(!model.sounds.loops.is_empty());
        }
    }
    println!("{models} models, {cues} with single sounds, {loops} with loops");
}
