//! Print what an event does: its actions, and the tree each one plays, with the states and groups it goes by.
//!
//! Usage: cargo run --release -p openstar-audio --example dump_event -- <Patch dir> <event name, hash or object id>... [states:<group>]
//!
//! `states:<group>` lists every object whose sound a state group changes, and what each state sets.

use std::collections::HashMap;
use std::sync::Arc;

use openstar_audio::bank::Bank;
use openstar_audio::hirc::Object;
use openstar_audio::system::OBJECT_BANKS;
use openstar_audio::{hash_name, AudioFiles, VfsAudioFiles};
use openstar_vfs::FileSystem;

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = args.next().expect("usage: dump_event <Patch dir> <event>...");
    let files = VfsAudioFiles::new(Arc::new(FileSystem::mount(&dir).expect("mount")));
    let mut objects: HashMap<u32, Object> = HashMap::new();
    for name in OBJECT_BANKS {
        let bytes = files.bank(hash_name(name)).expect("bank");
        let bank = Bank::parse(&bytes).expect("bank");
        objects.extend(bank.objects);
        for (group, times) in bank.settings.into_iter().flat_map(|s| s.state_times) {
            println!("state group {group}: {times:?}");
        }
    }
    for arg in args {
        println!("== {arg}");
        if let Some(group) = arg.strip_prefix("states:") {
            let group = group.parse().unwrap_or_else(|_| hash_name(group));
            let mut found: Vec<_> = objects.iter().filter(|(_, o)| o.node().is_some_and(|n| n.states.iter().any(|s| s.group == group))).collect();
            found.sort_by_key(|(id, _)| **id);
            for (id, object) in found {
                println!("{id}: {}", line(&objects, object));
            }
            continue;
        }
        show(&objects, arg.parse().unwrap_or_else(|_| hash_name(&arg)), 0);
    }
}

fn line(objects: &HashMap<u32, Object>, object: &Object) -> String {
    let kind = match object {
        Object::Action(a) => return format!("action {:#06x} on {} {:?} value {:?} except {:?}", a.kind, a.target, a.properties.0, a.value, a.except),
        Object::Event(_) => "event".into(),
        Object::State(p) => return format!("state {:?}", p.0.iter().map(|(id, v)| (*id, f32::from_bits(*v))).collect::<Vec<_>>()),
        Object::Sound(_, s) => format!("sound {} (streaming {}, bank {}, plug-in {:#x})", s.id, s.streaming, s.file, s.plugin),
        Object::RanSeq(_, r) => format!("random/sequence {r:?}"),
        Object::Switch(_, s) => format!("switch state {} group {} default {} {:?}", s.state, s.group, s.default, s.values),
        Object::Mixer(_) => "mixer".into(),
        Object::Blend(_, c, l) => format!("blend {c:?} {} layers", l.len()),
        Object::Bus(..) => "bus".into(),
        Object::Effect(e) => format!("effect {:#x}", e.plugin),
        Object::Segment(_, _, s) => format!("segment {:.0} ms {:?}", s.duration, s.markers),
        Object::Track(_, t) => format!("track {:?}", t.clips),
        Object::MusicSwitch(_, s) => format!("music switch {:?} {:?}", s.groups, s.tree),
        Object::MusicPlaylist(_, p) => format!("playlist {p:?}"),
        Object::Attenuation(_) => "attenuation".into(),
    };
    let Some(node) = object.node() else { return kind };
    let floats: Vec<_> = node.properties.0.iter().map(|(id, v)| if *id == 7 { (*id, *v as f32) } else { (*id, f32::from_bits(*v)) }).collect();
    let mut s = format!("{kind} | parent {} bus {} {floats:?}", node.parent, node.bus);
    if node.limit.most != 0 {
        s += &format!(" {:?}", node.limit);
    }
    for group in &node.states {
        s += &format!(" | states of {}:", group.group);
        for (state, object) in &group.states {
            s += &format!(" {state} -> {object} {}", objects.get(object).map_or("missing".into(), |o| line(objects, o)));
        }
    }
    s
}

fn show(objects: &HashMap<u32, Object>, id: u32, depth: usize) {
    let Some(object) = objects.get(&id) else { return println!("{:1$}{id}: missing", "", depth * 2) };
    println!("{:1$}{id}: {2}", "", depth * 2, line(objects, object));
    if depth > 12 {
        return;
    }
    let children: Vec<u32> = match object {
        Object::Event(actions) => actions.clone(),
        Object::Action(a) if a.kind >> 8 == 4 => {
            let mut at = a.target;
            while let Some(node) = objects.get(&at).and_then(Object::node) {
                if at != a.target {
                    println!("{:1$}above {at}: {2}", "", depth * 2, line(objects, &objects[&at]));
                }
                at = if node.parent != 0 { node.parent } else { node.bus };
            }
            vec![a.target]
        }
        Object::RanSeq(_, r) => r.playlist.iter().map(|p| p.0).collect(),
        Object::Switch(_, s) => s.values.iter().flat_map(|v| v.1.clone()).collect(),
        Object::Blend(_, c, _) => c.clone(),
        Object::Segment(_, tracks, _) => tracks.clone(),
        Object::MusicPlaylist(_, items) => items.iter().map(|i| i.segment).filter(|s| *s != 0).collect(),
        Object::MusicSwitch(_, s) => {
            let mut leaves: Vec<u32> = s.tree.iter().map(|t| t.1).filter(|t| objects.contains_key(t)).collect();
            leaves.sort_unstable();
            leaves.dedup();
            leaves
        }
        _ => Vec::new(),
    };
    for child in children {
        show(objects, child, depth + 1);
    }
}
