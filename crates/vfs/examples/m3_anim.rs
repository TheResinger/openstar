//! List a model's sequences (region, weight, blend, events) and its bones with a `ModelBone.tbl` id.
//! `m3_anim -- <Patch dir> <vfs path> [<sequence id>...]`

use openstar_vfs::{m3::Model, FileSystem};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [patch, path, ids @ ..] = args.as_slice() else {
        eprintln!("usage: m3_anim <Patch dir> <vfs path> [<sequence id>...]");
        return;
    };
    let ids: Vec<u16> = ids.iter().filter_map(|s| s.parse().ok()).collect();
    let fs = FileSystem::mount(patch).expect("mount");
    let model = Model::parse(&fs.read(path).expect("read")).expect("parse");
    println!("{} bones, {} sequences, {} events", model.bones.len(), model.animations.len(), model.events.len());
    for (i, b) in model.bones.iter().enumerate().filter(|(_, b)| b.id != 0xFFFF) {
        println!("bone {i} id {} parent {:?}", b.id, b.parent);
    }
    for a in model.animations.iter().filter(|a| ids.is_empty() || ids.contains(&a.sequence_id)) {
        let events: Vec<(u32, u32)> = model
            .events
            .iter()
            .filter(|e| (a.start_ms..a.end_ms).contains(&e.time_ms))
            .map(|e| (e.event, e.time_ms - a.start_ms))
            .collect();
        println!(
            "{}: {} ms flags {:#x} region {} weight {} blend {} events {events:?}",
            a.sequence_id, a.duration_ms(), a.flags, a.region, a.weight, a.blend_ms
        );
    }
}
