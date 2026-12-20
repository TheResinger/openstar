//! Time `.tex` decoding over real data, and hash what it decodes to compare a decoder change.
//!
//! `cargo run --release -p openstar-vfs --example tex_bench -- <Patch dir> [<path filter> [<count> [<hashes out>]]]`
//!
//! Reads the first `<count>` (default 300) `.tex` files whose path contains `<path filter>` (default `Art/Prop`)
//! into memory, then decodes each and prints the total time and one hash over every output. With `<hashes out>` it
//! also writes each file's hash, one per line, to diff between two builds.

use std::io::Write;
use std::time::{Duration, Instant};

use openstar_vfs::FileSystem;

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let patch = args.get(1).expect("usage: tex_bench <Patch dir> [<path filter> [<count> [<hashes out>]]]");
    let filter = args.get(2).map_or("art/prop", String::as_str).to_ascii_lowercase().replace('\\', "/");
    let count: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(300);
    let fs = FileSystem::mount(patch).expect("mount");

    let mut files = Vec::new();
    let mut read_time = Duration::ZERO;
    for archive in fs.archives() {
        let mut paths: Vec<_> = archive
            .walk()
            .into_iter()
            .filter(|(p, _)| {
                let p = p.to_ascii_lowercase().replace('\\', "/");
                p.ends_with(".tex") && p.contains(&filter)
            })
            .collect();
        paths.sort_by(|a, b| a.0.cmp(&b.0));
        for (path, entry) in paths {
            if files.len() >= count {
                break;
            }
            let start = Instant::now();
            let bytes = archive.read(&entry);
            read_time += start.elapsed();
            if let Ok(bytes) = bytes {
                files.push((path, bytes));
            }
        }
    }
    println!(
        "{} textures, {:.1} MiB as stored, read from the archives in {:.0} ms",
        files.len(),
        files.iter().map(|f| f.1.len()).sum::<usize>() as f64 / 1048576.0,
        read_time.as_secs_f64() * 1000.0
    );

    let mut total = Duration::ZERO;
    let mut all = 0u64;
    let mut pixels = 0usize;
    let mut lines = Vec::new();
    // Time per (storage mode, pixel mode or raw format).
    let mut by_kind: std::collections::BTreeMap<(u32, u32), (usize, Duration, usize)> = Default::default();
    let field = |b: &[u8], at: usize| b.get(at..at + 4).map_or(0, |s| u32::from_le_bytes(s.try_into().unwrap()));
    for (path, bytes) in &files {
        let start = Instant::now();
        let decoded = openstar_vfs::tex::decode(bytes);
        let took = start.elapsed();
        total += took;
        let storage = field(bytes, 0x20);
        let kind = (storage, if storage == 1 { field(bytes, 0x24) } else { field(bytes, 0x1C) });
        let e = by_kind.entry(kind).or_default();
        e.0 += 1;
        e.1 += took;
        e.2 += decoded.as_ref().map_or(0, |t| t.rgba.len() / 4);
        let h = match &decoded {
            Ok(t) => {
                pixels += t.rgba.len() / 4;
                fnv(&t.rgba)
            }
            Err(_) => 0,
        };
        all = all.rotate_left(5) ^ h;
        lines.push(format!("{h:016x} {path}"));
    }
    println!(
        "decoded in {:.0} ms ({:.2} ms each, {:.1} Mpx/s), hash {all:016x}",
        total.as_secs_f64() * 1000.0,
        total.as_secs_f64() * 1000.0 / files.len().max(1) as f64,
        pixels as f64 / total.as_secs_f64().max(1e-9) / 1e6
    );
    for ((storage, kind), (n, took, px)) in &by_kind {
        let what = if *storage == 1 { "pixel mode" } else { "format" };
        println!(
            "  storage {storage} {what} {kind:>2}: {n:>4} textures, {:>6.0} ms, {:.1} Mpx/s",
            took.as_secs_f64() * 1000.0,
            *px as f64 / took.as_secs_f64().max(1e-9) / 1e6
        );
    }
    if let Some(out) = args.get(4) {
        let mut f = std::fs::File::create(out).expect("create hashes file");
        for l in lines {
            writeln!(f, "{l}").unwrap();
        }
    }
}
