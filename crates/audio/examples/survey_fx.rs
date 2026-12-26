//! Survey the banks' effects (types 18, 19), auxiliary buses (20), and which nodes use them.
//!
//! Usage: cargo run --release -p openstar-audio --example survey_fx -- <Patch dir>

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use openstar_audio::bank::Bank;
use openstar_audio::hirc::{Object, Reader};
use openstar_audio::{AudioFiles, VfsAudioFiles};
use openstar_vfs::FileSystem;

fn main() {
    let dir = std::env::args().nth(1).expect("usage: survey_fx <Patch dir>");
    let files = VfsAudioFiles::new(Arc::new(FileSystem::mount(&dir).expect("mount")));
    let mut plugin_of: HashMap<u32, u32> = HashMap::new();
    let mut nodes = Vec::new();
    let mut ids: Vec<u32> = files.bank_ids().collect();
    ids.sort_unstable();
    for id in ids {
        let Some(bytes) = files.bank(id) else { continue };
        let mut r = Reader::new(&bytes);
        while r.remaining() >= 8 {
            let tag = r.u32().unwrap().to_le_bytes();
            let size = r.u32().unwrap() as usize;
            let chunk = r.bytes(size).unwrap();
            if &tag != b"HIRC" {
                continue;
            }
            let mut c = Reader::new(chunk);
            for _ in 0..c.u32().unwrap() {
                let kind = c.u8().unwrap();
                let size = c.u32().unwrap() as usize;
                let mut b = Reader::new(c.bytes(size).unwrap());
                if matches!(kind, 18 | 19) {
                    plugin_of.insert(b.u32().unwrap(), b.u32().unwrap());
                }
            }
        }
        let bank = Bank::parse(&bytes).expect("bank");
        for (oid, object) in bank.objects {
            if let Some(node) = object.node() {
                let kind = match object {
                    Object::Bus(..) => "bus",
                    Object::Sound(..) => "sound",
                    _ => "other",
                };
                nodes.push((id, oid, kind, node.clone()));
            }
        }
    }
    let mut by_plugin: BTreeMap<(u32, &str), usize> = BTreeMap::new();
    let mut aux_to: BTreeMap<u32, usize> = BTreeMap::new();
    let (mut use_game, mut override_game) = (0, 0);
    for (bank, oid, kind, node) in &nodes {
        for slot in &node.effects {
            let plugin = plugin_of.get(&slot.effect).copied().unwrap_or(0);
            *by_plugin.entry((plugin, kind)).or_default() += 1;
            if *kind == "bus" || plugin >> 16 == 115 || plugin >> 16 == 118 {
                println!("bank {bank} {kind} {oid}: slot {} effect {} plugin {plugin:#x} rendered {}", slot.index,
                    slot.effect, slot.rendered);
            }
        }
        for bus in node.aux.user.iter().filter(|b| **b != 0) {
            *aux_to.entry(*bus).or_default() += 1;
        }
        use_game += usize::from(node.aux.use_game);
        override_game += usize::from(node.aux.override_game);
        if node.aux.user.iter().any(|b| *b != 0) {
            let props: Vec<_> = node.properties.0.iter().map(|(i, v)| (i, f32::from_bits(*v))).collect();
            println!("bank {bank} {kind} {oid} sends {:?}, properties {props:?}", node.aux);
        }
    }
    println!("{} nodes; effects by (plugin, kind): {by_plugin:x?}", nodes.len());
    println!("user aux sends to: {aux_to:?}; use game sends {use_game}, override {override_game}");
}
