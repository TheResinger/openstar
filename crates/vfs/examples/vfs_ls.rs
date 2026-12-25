//! Mount a WildStar data folder and list / extract files.
//!
//! Usage:
//!   cargo run -p openstar-vfs --example vfs_ls -- <dir>
//!   cargo run -p openstar-vfs --example vfs_ls -- <dir> "ClientData://path/to/file" [out]
//!   cargo run -p openstar-vfs --example vfs_ls -- <dir> "terrain:Map/Eastern[@x,z]"
//!   cargo run -p openstar-vfs --example vfs_ls -- <dir> "water:Map/Eastern"
//!   cargo run -p openstar-vfs --example vfs_ls -- <dir> "text:0x9160f,108"
//!   cargo run -p openstar-vfs --example vfs_ls -- <dir> "dgn:ClientData://Art/Structure/.../Foo.dgn"
//!   cargo run -p openstar-vfs --example vfs_ls -- <dir> "i3:ClientData://Art/.../building.i3"
//!
//! With no qualified path it prints each mounted archive, its file count, and a
//! sample of paths. With one it reads the file and either writes it to `out` or
//! reports its size and a short hex preview.

use std::process::ExitCode;

use openstar_vfs::FileSystem;

fn main() -> ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    let mut args = std::env::args().skip(1);
    let Some(dir) = args.next() else {
        eprintln!("usage: vfs_ls <dir> [\"Archive://inner/path\"] [out-file]");
        return ExitCode::FAILURE;
    };
    let target = args.next();
    let out_file = args.next();

    let fs = match FileSystem::mount(&dir) {
        Ok(fs) => fs,
        Err(e) => {
            eprintln!("mount failed: {e}");
            return ExitCode::FAILURE;
        }
    };

    for w in fs.warnings() {
        eprintln!("warning: {w}");
    }

    if fs.archives().is_empty() {
        eprintln!("no .index/.archive pairs found under {dir}");
        return ExitCode::FAILURE;
    }

    match target {
        None => {
            for archive in fs.archives() {
                let files = archive.walk();
                println!(
                    "{} — {} blocks, {} files ({})",
                    archive.name(),
                    archive.file_count(),
                    files.len(),
                    archive.index_path().display(),
                );
                for (path, file) in files.iter().take(10) {
                    println!("    {:>12}  {:?}  {}", file.uncompressed_size, file.compression, path);
                }
                if files.len() > 10 {
                    println!("    … {} more", files.len() - 10);
                }
            }
            ExitCode::SUCCESS
        }
        // `props:<map asset>` lists every prop placed in a map's tiles, e.g.
        // `props:Map\CharacterSelectionLighting` (World.tbl assetPath).
        Some(t) if t.starts_with("props:") => {
            let props = openstar_vfs::area::load_map_props(&fs, &t["props:".len()..]);
            for p in &props {
                let [x, y, z] = p.position;
                let [qx, qy, qz, qw] = p.rotation;
                println!(
                    "{:8x} {:?} guid={} f={:#x} s={:.3} q=({qx:.4} {qy:.4} {qz:.4} {qw:.4}) p=({x:.2} {y:.2} {z:.2}) c={:.2?} {} {:x?}",
                    p.unique_id, p.model_type, p.guid, p.flags, p.scale, p.colour, p.path, p.details
                );
            }
            println!("{} props", props.len());
            ExitCode::SUCCESS
        }
        // `terrain:<map asset>` parses every tile's terrain cells and reports
        // counts, the height range and how many props stand on the terrain;
        // `terrain:<map asset>@<x>,<z>` prints the terrain height there.
        Some(t) if t.starts_with("terrain:") => terrain(&fs, &t["terrain:".len()..]),
        // `water:<map asset>` lists every cell's water: its type, layers, size and box.
        Some(t) if t.starts_with("water:") => water(&fs, &t["water:".len()..]),
        // `dgn:Archive://path.dgn` prints a building: its structure, its dressings and each one's first props.
        Some(t) if t.starts_with("dgn:") => dgn(&fs, &t["dgn:".len()..]),
        // `i3:<path>` summarises a structure's index or one of its sectors.
        Some(t) if t.starts_with("i3:") => structure(&fs, &t["i3:".len()..]),
        // `grep:<substr>` lists every path containing `substr` (case-insensitive).
        Some(t) if t.starts_with("grep:") => {
            let needle = t["grep:".len()..].to_ascii_lowercase();
            for archive in fs.archives() {
                for (path, file) in archive.walk() {
                    if path.to_ascii_lowercase().contains(&needle) {
                        println!("{}://{path}  ({} bytes)", archive.name(), file.uncompressed_size);
                    }
                }
            }
            ExitCode::SUCCESS
        }
        // `find:substr` — search every archive's paths for a case-insensitive
        // substring and print the matches.
        Some(q) if q.starts_with("find:") => {
            let needle = q["find:".len()..].to_lowercase();
            let mut hits = 0;
            for archive in fs.archives() {
                for (path, file) in archive.walk() {
                    if path.to_lowercase().contains(&needle) {
                        println!(
                            "{}://{}  ({} bytes, {:?})",
                            archive.name(),
                            path,
                            file.uncompressed_size,
                            file.compression
                        );
                        hits += 1;
                        if hits >= 200 {
                            println!("… stopping at 200 matches");
                            return ExitCode::SUCCESS;
                        }
                    }
                }
            }
            println!("{hits} match(es)");
            ExitCode::SUCCESS
        }
        // `tex:Archive://path.tex` — decode a texture and report stats; with an
        // out path ending in .ppm, dump an RGB preview.
        Some(q) if q.starts_with("tex:") => {
            let qualified = &q["tex:".len()..];
            let bytes = match fs.read(qualified) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("read {qualified}: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match openstar_vfs::tex::decode(&bytes) {
                Ok(t) => {
                    let (mut rsum, mut asum) = (0u64, 0u64);
                    for px in t.rgba.as_chunks::<4>().0 {
                        rsum += px[0] as u64;
                        asum += px[3] as u64;
                    }
                    let n = (t.width * t.height) as u64;
                    println!(
                        "{qualified}: {}x{}, avg R={}, avg A={}",
                        t.width,
                        t.height,
                        rsum / n,
                        asum / n
                    );
                    if let Some(out) = out_file {
                        if out.ends_with(".ppm") {
                            let mut ppm = format!("P6\n{} {}\n255\n", t.width, t.height).into_bytes();
                            for px in t.rgba.as_chunks::<4>().0 {
                                ppm.extend_from_slice(&px[0..3]);
                            }
                            std::fs::write(&out, ppm).ok();
                            println!("wrote preview {out}");
                        } else if out.ends_with(".rgba") {
                            // Raw RGBA8 (alpha kept), dimensions in the line above.
                            std::fs::write(&out, &t.rgba).ok();
                            println!("wrote raw {out} ({}x{})", t.width, t.height);
                        }
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("decode {qualified}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        // `sky:Archive://path.sky` — parse a sky and list its model references.
        Some(q) if q.starts_with("sky:") => {
            let qualified = &q["sky:".len()..];
            let bytes = match fs.read(qualified) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("read {qualified}: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match openstar_vfs::sky::Sky::parse(&bytes) {
                Ok(s) => {
                    println!("{qualified}: {} models", s.models.len());
                    for m in &s.models {
                        println!("  sort {:>3} kind 0x{:04X}  {}", m.sort_order, m.kind, m.path);
                        // Placement and tint at 06:00 (the PreGame scenes' time).
                        if let Some(v) = m.sample(6 * 3600) {
                            println!(
                                "      @06:00 elev {:.1} azim {:.1} tint [{:.2} {:.2} {:.2} {:.2}] ({} keys)",
                                v.elevation, v.azimuth, v.tint[0], v.tint[1], v.tint[2], v.tint[3],
                                m.track.keys.len()
                            );
                        }
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("parse {qualified}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        // `tbl:Archive://DB/Foo.tbl[@id][#field]` — parse a game table and dump
        // its columns. With no suffix, prints the field list and the first few
        // records; `@id` dumps the single record with that id (all fields); a
        // trailing `#substr` filters which columns are shown.
        // `tblgrep:<table path>|<substr>` prints every record with a field whose
        // value contains `substr` (case-insensitive), non-zero fields only.
        // `text:<id>[,<id>...]` prints those localized texts (`en-US.bin`), ids in decimal or 0x hex.
        Some(q) if q.starts_with("text:") => {
            let lang = match fs.read("ClientDataEN://en-US.bin").map_err(|e| e.to_string()).and_then(|b| {
                openstar_vfs::ltex::LanguageFile::parse(&b).map_err(|e| e.to_string())
            }) {
                Ok(l) => l,
                Err(e) => {
                    eprintln!("en-US.bin: {e}");
                    return ExitCode::FAILURE;
                }
            };
            for id in q["text:".len()..].split(',') {
                let n = match id.strip_prefix("0x") {
                    Some(h) => u32::from_str_radix(h, 16),
                    None => id.parse(),
                };
                match n {
                    Ok(n) => println!("{n} (0x{n:x}): {:?}", lang.get(n)),
                    Err(_) => eprintln!("not an id: {id}"),
                }
            }
            ExitCode::SUCCESS
        }
        Some(q) if q.starts_with("tblgrep:") => {
            let Some((path, needle)) = q["tblgrep:".len()..].split_once('|') else {
                eprintln!("usage: tblgrep:<table path>|<substr>");
                return ExitCode::FAILURE;
            };
            let needle = needle.to_lowercase();
            let table = match fs.read(path).map(|b| openstar_vfs::tbl::Tbl::parse(&b)) {
                Ok(Ok(t)) => t,
                _ => {
                    eprintln!("can't read table {path}");
                    return ExitCode::FAILURE;
                }
            };
            for rec in 0..table.record_count() {
                let vals: Vec<(String, String)> = table
                    .fields()
                    .iter()
                    .enumerate()
                    .map(|(fi, f)| (f.name.clone(), table.display(rec, fi)))
                    .collect();
                if vals.iter().any(|(_, v)| v.to_lowercase().contains(&needle)) {
                    let line: Vec<String> = vals
                        .into_iter()
                        .filter(|(_, v)| !v.is_empty() && v != "0")
                        .map(|(n, v)| format!("{n}={v}"))
                        .collect();
                    println!("{}", line.join(" "));
                }
            }
            ExitCode::SUCCESS
        }
        Some(q) if q.starts_with("tbl:") => {
            let spec = &q["tbl:".len()..];
            let (spec, field_filter) = match spec.split_once('#') {
                Some((s, f)) => (s, Some(f.to_lowercase())),
                None => (spec, None),
            };
            let (qualified, id) = match spec.split_once('@') {
                Some((p, i)) => (p, i.parse::<u32>().ok()),
                None => (spec, None),
            };
            let bytes = match fs.read(qualified) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("read {qualified}: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let table = match openstar_vfs::tbl::Tbl::parse(&bytes) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("parse {qualified}: {e}");
                    return ExitCode::FAILURE;
                }
            };
            println!(
                "{} ({} records, {} fields)",
                table.name(),
                table.record_count(),
                table.fields().len()
            );
            let show = |name: &str| {
                field_filter
                    .as_ref()
                    .map(|f| name.to_lowercase().contains(f))
                    .unwrap_or(true)
            };
            let dump = |rec: usize| {
                for (fi, f) in table.fields().iter().enumerate() {
                    if !show(&f.name) {
                        continue;
                    }
                    println!("    {:<28} = {}", f.name, tbl_value(&table, rec, fi));
                }
            };
            match id {
                Some(id) => match table.record_for_id(id) {
                    Some(rec) => {
                        println!("  id {id} -> record {rec}:");
                        dump(rec);
                    }
                    None => println!("  id {id}: no record"),
                },
                None => {
                    for (fi, f) in table.fields().iter().enumerate() {
                        if show(&f.name) {
                            println!("  field {fi}: {} ({:?})", f.name, f.field_type);
                        }
                    }
                    for rec in 0..table.record_count().min(5) {
                        println!("  record {rec}:");
                        dump(rec);
                    }
                }
            }
            ExitCode::SUCCESS
        }
        // `m3:Archive://path.m3` — parse a model, print structure stats, and
        // (with an .ppm out path) rasterize a shaded orthographic preview.
        Some(q) if q.starts_with("m3:") => {
            let qualified = &q["m3:".len()..];
            let bytes = match fs.read(qualified) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("read {qualified}: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match openstar_vfs::m3::Model::parse(&bytes) {
                Ok(m) => {
                    println!(
                        "{qualified}: {} verts, {} tris, {} submeshes, {} materials, {} textures",
                        m.vertices.len(),
                        m.triangle_count(),
                        m.submeshes.len(),
                        m.materials.len(),
                        m.textures.len(),
                    );
                    println!(
                        "  aabb min [{:.2} {:.2} {:.2}] max [{:.2} {:.2} {:.2}]",
                        m.aabb_min[0],
                        m.aabb_min[1],
                        m.aabb_min[2],
                        m.aabb_max[0],
                        m.aabb_max[1],
                        m.aabb_max[2],
                    );
                    println!("  collision: {} meshes, bounds {:?}..{:?}", m.collision.len(), m.collision_min, m.collision_max);
                    for (ci, c) in m.collision.iter().enumerate() {
                        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
                        for v in &c.vertices {
                            for a in 0..3 {
                                lo[a] = lo[a].min(v[a]);
                                hi[a] = hi[a].max(v[a]);
                            }
                        }
                        println!("    mesh {ci}: {} verts, {} tris, {} trees, {:.2?}..{:.2?}", c.vertices.len(), c.indices.len() / 3, c.trees.len(), lo, hi);
                    }
                    for (i, s) in m.submeshes.iter().enumerate() {
                        let tex = s
                            .material
                            .and_then(|mi| m.materials.get(mi))
                            .and_then(|mat| mat.diffuse_texture())
                            .and_then(|ti| m.textures.get(ti))
                            .map(|t| t.path.as_str())
                            .unwrap_or("<none>");
                        let key = m.geoset_key(s.geoset_id);
                        println!(
                            "  submesh {i}: idx {}..+{}  vtx {}..+{}  mat {:?}  geoset {} key {:?}{} anat {} flags 0x{:02X}  tex {tex}",
                            s.start_index,
                            s.index_count,
                            s.start_vertex,
                            s.vertex_count,
                            s.material,
                            s.geoset_id,
                            key,
                            if m.geoset_default_on(s.geoset_id) { " default" } else { "" },
                            s.anatomy_id,
                            s.flags,
                        );
                    }
                    for (i, mat) in m.materials.iter().enumerate() {
                        println!(
                            "  material {i}: type={} blend={} flags=0x{:X} light ids {:?} layers={}",
                            mat.type_id,
                            mat.blend,
                            mat.flags,
                            mat.light_ids,
                            mat.layers.len(),
                        );
                        for (li, l) in mat.layers.iter().enumerate() {
                            let tex = |t: Option<usize>| {
                                t.and_then(|t| m.textures.get(t)).map_or("-".to_string(), |t| {
                                    let name = t.path.rsplit('\\').next().unwrap_or(&t.path);
                                    t.slot.map_or(name.to_string(), |slot| format!("{name} (slot {slot})"))
                                })
                            };
                            println!(
                                "      layer {li}: uv_mode {} sources {:?} gates {:?} values {:?} a={} b={}",
                                l.uv_mode, l.sources, l.gates, l.channel_values, tex(l.texture_a), tex(l.texture_b)
                            );
                        }
                    }
                    // Skinning / skeleton summary.
                    let skinned = m
                        .vertices
                        .iter()
                        .filter(|v| v.bone_weights[0] < 0.999 || v.bone_indices != [0; 4])
                        .count();
                    println!(
                        "  skeleton: {} bones, {} animations, {}/{} verts skinned",
                        m.bones.len(),
                        m.animations.len(),
                        skinned,
                        m.vertices.len(),
                    );
                    let out_of_order = m
                        .bones
                        .iter()
                        .enumerate()
                        .filter(|(i, b)| b.parent.is_some_and(|p| p >= *i))
                        .count();
                    let no_rot = m.bones.iter().filter(|b| b.rotation.is_empty()).count();
                    let no_trans = m.bones.iter().filter(|b| b.translation.is_empty()).count();
                    println!(
                        "  bone order: {out_of_order} with parent >= self; {no_rot} no-rot, {no_trans} no-trans tracks"
                    );
                    for c in &m.cameras {
                        let (lo, hi) = c.fov.iter().fold((f32::MAX, f32::MIN), |(a, b), &(_, v)| {
                            (a.min(v), b.max(v))
                        });
                        println!(
                            "  camera {}: bone {} aspect {:.3} fov {:.1}..{:.1} deg ({} keys) near {} far {}{}",
                            c.id,
                            c.bone,
                            c.aspect,
                            lo.to_degrees(),
                            hi.to_degrees(),
                            c.fov.len(),
                            c.near,
                            c.far,
                            if c.orthographic { format!(" ortho size {}", c.ortho_size) } else { String::new() },
                        );
                    }
                    for (i, l) in m.lights.iter().enumerate() {
                        let masks = l.masks.map(|t| t.and_then(|t| m.textures.get(t)).map_or("-", |t| t.path.as_str()));
                        println!("  light {i}: {:?} on bone {} masks {masks:?}", l.kind, l.bone);
                        let halves = [
                            ("tip", &l.tip), ("slant x", &l.slant[0]), ("slant y", &l.slant[1]),
                            ("intensity", &l.intensity), ("edge 0", &l.edge[0]), ("edge 1", &l.edge[1]),
                            ("edge 2", &l.edge[2]), ("edge 3", &l.edge[3]), ("near 0", &l.near[0]),
                            ("near 1", &l.near[1]), ("far 0", &l.far[0]), ("far 1", &l.far[1]),
                        ];
                        for (name, colours) in [("ambient", &l.ambient), ("colour", &l.colour)] {
                            for (t, [b, g, r, _]) in colours {
                                println!("      {name} at {t}: ({r}, {g}, {b})");
                            }
                        }
                        for (name, track) in halves.into_iter().filter(|(_, t)| !t.is_empty()) {
                            println!("      {name}: {track:?}");
                        }
                    }
                    if !m.attachments.is_empty() {
                        let list: Vec<String> =
                            m.attachments.iter().map(|a| format!("{}→{}", a.id, a.bone)).collect();
                        println!("  attachments (id→bone): {}", list.join(" "));
                    }
                    if std::env::var("OPENSTAR_M3_BONEIDS").is_ok() {
                        let keyed: std::collections::BTreeSet<u16> =
                            m.bones.iter().map(|b| b.id).filter(|&id| id != 0xFFFF).collect();
                        println!("  keyed bone ids ({}): {keyed:?}", keyed.len());
                        // Bones matching ids in OPENSTAR_M3_SHOWIDS (comma list).
                        let show: Vec<u16> = std::env::var("OPENSTAR_M3_SHOWIDS")
                            .unwrap_or_default()
                            .split(',')
                            .filter_map(|s| s.trim().parse().ok())
                            .collect();
                        for (i, b) in m.bones.iter().enumerate() {
                            if show.contains(&b.id) {
                                println!(
                                    "  bone {i}: id {} parent {:?} bindpos [{:.3} {:.3} {:.3}]",
                                    b.id, b.parent, b.bind_position[0], b.bind_position[1], b.bind_position[2]
                                );
                                let ib = b.inverse_bind;
                                println!(
                                    "    invbind rows: [{:.3} {:.3} {:.3} {:.3}] [{:.3} {:.3} {:.3} {:.3}] [{:.3} {:.3} {:.3} {:.3}] [{:.3} {:.3} {:.3} {:.3}]",
                                    ib[0], ib[1], ib[2], ib[3], ib[4], ib[5], ib[6], ib[7],
                                    ib[8], ib[9], ib[10], ib[11], ib[12], ib[13], ib[14], ib[15],
                                );
                            }
                        }
                    }
                    if std::env::var("OPENSTAR_M3_POS").is_ok() {
                        // Are submesh indices global or local to start_vertex?
                        for (si, sm) in m.submeshes.iter().enumerate().take(4) {
                            let lo = sm.start_index as usize;
                            let hi = lo + sm.index_count as usize;
                            let (mn, mx) = m.indices[lo..hi]
                                .iter()
                                .fold((u32::MAX, 0u32), |(a, b), &x| (a.min(x), b.max(x)));
                            println!(
                                "  sm{si}: start_vtx {} vcount {} -> index range [{mn}..{mx}]",
                                sm.start_vertex, sm.vertex_count
                            );
                        }
                    }
                    if std::env::var("OPENSTAR_M3_POS").is_ok() {
                        let mut ys: Vec<f32> = m.vertices.iter().map(|v| v.position[1]).collect();
                        ys.sort_by(|a, b| a.partial_cmp(b).unwrap());
                        let pct = |p: f32| ys[((ys.len() - 1) as f32 * p) as usize];
                        println!(
                            "  Y pct: min {:.2} 5% {:.2} 25% {:.2} 50% {:.2} 75% {:.2} 95% {:.2} max {:.2}",
                            ys[0], pct(0.05), pct(0.25), pct(0.5), pct(0.75), pct(0.95), ys[ys.len()-1]
                        );
                        // list the 8 lowest-Y verts with full position + skin
                        let mut idx: Vec<usize> = (0..m.vertices.len()).collect();
                        idx.sort_by(|&a, &b| m.vertices[a].position[1].partial_cmp(&m.vertices[b].position[1]).unwrap());
                        for &i in idx.iter().take(8) {
                            let v = &m.vertices[i];
                            println!(
                                "  low v{i}: pos [{:.2} {:.2} {:.2}] bones {:?} w [{:.2} {:.2} {:.2} {:.2}]",
                                v.position[0], v.position[1], v.position[2], v.bone_indices,
                                v.bone_weights[0], v.bone_weights[1], v.bone_weights[2], v.bone_weights[3]
                            );
                        }
                    }
                    if let Some(v) = m.vertices.iter().find(|v| v.bone_weights[0] < 0.999) {
                        println!(
                            "  sample skin: bones {:?} weights [{:.2} {:.2} {:.2} {:.2}]",
                            v.bone_indices,
                            v.bone_weights[0],
                            v.bone_weights[1],
                            v.bone_weights[2],
                            v.bone_weights[3],
                        );
                    }
                    for (i, a) in m.animations.iter().enumerate().take(8) {
                        println!(
                            "  anim {i}: seq {} flags 0x{:X} {}..{} ms{}",
                            a.sequence_id, a.flags, a.start_ms, a.end_ms,
                            if a.loops() { " (loops)" } else { "" },
                        );
                    }
                    // inverse_bind is column-major: translation at [12,13,14].
                    for (i, b) in m.bones.iter().enumerate().take(4) {
                        println!(
                            "  bone {i}: parent {:?} flags 0x{:X} bindpos [{:.2} {:.2} {:.2}] invbind_t [{:.2} {:.2} {:.2}]",
                            b.parent, b.flags,
                            b.bind_position[0], b.bind_position[1], b.bind_position[2],
                            b.inverse_bind[12], b.inverse_bind[13], b.inverse_bind[14],
                        );
                        let r = &b.inverse_bind;
                        println!(
                            "      invbind rot cols [{:.3} {:.3} {:.3}] [{:.3} {:.3} {:.3}] [{:.3} {:.3} {:.3}]",
                            r[0], r[1], r[2], r[4], r[5], r[6], r[8], r[9], r[10]
                        );
                    }
                    if let Some(out) = out_file {
                        if out.ends_with(".ppm") {
                            render_m3_ppm(&m, &out);
                            println!("wrote preview {out}");
                        }
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("parse {qualified}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Some(qualified) => match fs.read(&qualified) {
            Ok(bytes) => {
                if let Some(out) = out_file {
                    if let Err(e) = std::fs::write(&out, &bytes) {
                        eprintln!("write {out}: {e}");
                        return ExitCode::FAILURE;
                    }
                    println!("wrote {} bytes to {out}", bytes.len());
                } else {
                    let n = bytes.len().min(64);
                    let hex: String = bytes[..n].iter().map(|b| format!("{b:02x} ")).collect();
                    println!("{} bytes; first {n}:\n{hex}", bytes.len());
                }
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("read {qualified}: {e}");
                ExitCode::FAILURE
            }
        },
    }
}

/// Rasterize a model to a shaded orthographic PPM so geometry can be eyeballed
/// without a GPU. Looks down -Z, fits the model's AABB to the image, and shades
/// each triangle by a simple head-lit Lambert term with a z-buffer.
fn render_m3_ppm(m: &openstar_vfs::m3::Model, out: &str) {
    const W: usize = 512;
    const H: usize = 512;
    let mut color = vec![18u8; W * H * 3]; // dark backdrop
    let mut depth = vec![f32::NEG_INFINITY; W * H];

    // Fit the AABB (fall back to the vertex extent if absent).
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for v in &m.vertices {
        for c in 0..3 {
            lo[c] = lo[c].min(v.position[c]);
            hi[c] = hi[c].max(v.position[c]);
        }
    }
    if m.vertices.is_empty() {
        std::fs::write(out, format!("P6\n{W} {H}\n255\n").into_bytes()).ok();
        return;
    }
    let center = [
        (lo[0] + hi[0]) * 0.5,
        (lo[1] + hi[1]) * 0.5,
        (lo[2] + hi[2]) * 0.5,
    ];
    let extent = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(1e-6);
    let scale = (W.min(H) as f32) * 0.9 / extent;

    let project = |p: [f32; 3]| -> (f32, f32, f32) {
        // X right, Y up (flip to image space), Z toward viewer.
        let x = (p[0] - center[0]) * scale + W as f32 * 0.5;
        let y = H as f32 * 0.5 - (p[1] - center[1]) * scale;
        (x, y, p[2])
    };

    for tri in m.indices.as_chunks::<3>().0 {
        let (a, b, c) = (
            m.vertices.get(tri[0] as usize),
            m.vertices.get(tri[1] as usize),
            m.vertices.get(tri[2] as usize),
        );
        let (Some(a), Some(b), Some(c)) = (a, b, c) else {
            continue;
        };
        let pa = project(a.position);
        let pb = project(b.position);
        let pc = project(c.position);

        // Flat normal for shading (robust even if vertex normals are absent).
        let e1 = [
            b.position[0] - a.position[0],
            b.position[1] - a.position[1],
            b.position[2] - a.position[2],
        ];
        let e2 = [
            c.position[0] - a.position[0],
            c.position[1] - a.position[1],
            c.position[2] - a.position[2],
        ];
        let n = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        let nlen = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
        let shade = ((n[2] / nlen).abs() * 0.8 + 0.2).clamp(0.0, 1.0);
        let lum = (shade * 235.0) as u8;

        // Bounding box of the triangle in screen space.
        let minx = pa.0.min(pb.0).min(pc.0).floor().max(0.0) as usize;
        let maxx = (pa.0.max(pb.0).max(pc.0).ceil() as usize).min(W - 1);
        let miny = pa.1.min(pb.1).min(pc.1).floor().max(0.0) as usize;
        let maxy = (pa.1.max(pb.1).max(pc.1).ceil() as usize).min(H - 1);

        let area = edge(pa, pb, pc);
        if area.abs() < 1e-6 {
            continue;
        }

        for y in miny..=maxy {
            for x in minx..=maxx {
                let p = (x as f32 + 0.5, y as f32 + 0.5, 0.0);
                let w0 = edge(pb, pc, p);
                let w1 = edge(pc, pa, p);
                let w2 = edge(pa, pb, p);
                // Inside test for either winding.
                let inside = (w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0)
                    || (w0 <= 0.0 && w1 <= 0.0 && w2 <= 0.0);
                if !inside {
                    continue;
                }
                let z = (w0 * pa.2 + w1 * pb.2 + w2 * pc.2) / area;
                let di = y * W + x;
                if z > depth[di] {
                    depth[di] = z;
                    let ci = di * 3;
                    color[ci] = lum;
                    color[ci + 1] = lum;
                    color[ci + 2] = lum;
                }
            }
        }
    }

    let mut ppm = format!("P6\n{W} {H}\n255\n").into_bytes();
    ppm.extend_from_slice(&color);
    std::fs::write(out, ppm).ok();
}

/// Signed area of the triangle (a, b, p) in screen space.
fn edge(a: (f32, f32, f32), b: (f32, f32, f32), p: (f32, f32, f32)) -> f32 {
    (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
}

/// Format one table cell by its field type, for the `tbl:` preview.
fn tbl_value(table: &openstar_vfs::tbl::Tbl, rec: usize, field: usize) -> String {
    use openstar_vfs::tbl::FieldType;
    match table.fields()[field].field_type {
        FieldType::Single => format!("{:.6}", table.get_single(rec, field)),
        FieldType::Boolean => table.get_bool(rec, field).to_string(),
        FieldType::ULong => table.get_ulong(rec, field).to_string(),
        FieldType::String => format!("{:?}", table.get_string(rec, field)),
        _ => table.get_uint(rec, field).to_string(),
    }
}

/// Every sheet of water of map `asset`, one a line, for finding places to look at.
fn water(fs: &FileSystem, asset: &str) -> ExitCode {
    use openstar_vfs::area;
    let mut meshes = 0;
    for z in 0..128 {
        for x in 0..128 {
            if fs.find(&tile_path(asset, x, z)).is_none() {
                continue;
            }
            for cell in area::load_tile(fs, asset, x, z).iter().flat_map(|a| &a.cells) {
                for w in &cell.water {
                    let (low, high) = w.bounds();
                    println!(
                        "{z:02x}{x:02x} cell {:2},{:2} type {} layers {:?} shore {} x {} x {} triangles {} from {low:.1?} to {high:.1?}",
                        cell.x, cell.z, w.water_type, w.layers, w.shore_layer, w.shore_scale, w.shore_tiling,
                        w.indices.len() / 3,
                    );
                    meshes += 1;
                }
            }
        }
    }
    println!("{meshes} meshes");
    ExitCode::SUCCESS
}

fn tile_path(asset: &str, x: u8, z: u8) -> String {
    let (dir, stem) = openstar_vfs::area::map_dir_and_stem(asset);
    format!("ClientData://{dir}/{}", openstar_vfs::area::tile_file_name(&stem, x, z))
}

/// The `dgn:` mode.
fn dgn(fs: &FileSystem, qualified: &str) -> ExitCode {
    use openstar_vfs::dgn::{qualified_path, Dgn, Dressing};

    /// Props printed of each dressing.
    const SHOWN: usize = 5;

    let building = match fs.read(qualified).map_err(|e| e.to_string()).and_then(|b| {
        Dgn::parse(&b).map_err(|e| e.to_string())
    }) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{qualified}: {e}");
            return ExitCode::FAILURE;
        }
    };
    println!("{} {{{}}}\n  structure {}", building.name, building.guid, building.structure);
    let mut result = ExitCode::SUCCESS;
    for r in &building.dressings {
        println!("  dressing {} {:?} {}", r.id, r.name, r.path);
        let dressing = match fs.read(&qualified_path(&r.path)).map_err(|e| e.to_string()).and_then(|b| {
            Dressing::parse(&b).map_err(|e| e.to_string())
        }) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("    {e}");
                result = ExitCode::FAILURE;
                continue;
            }
        };
        let flagged = dressing.props.iter().filter(|p| p.is_unqueried()).count();
        println!("    {} props, {flagged} with flag 0x20", dressing.props.len());
        for s in &dressing.sector_skies {
            println!("    sector {:08x} sky {}", s.sector, s.sky);
        }
        for p in dressing.props.iter().take(SHOWN) {
            let ([x, y, z], [qx, qy, qz, qw]) = (p.position, p.rotation);
            println!(
                "    {:6} f={:x} s={:.3} q=({qx:.4} {qy:.4} {qz:.4} {qw:.4}) p=({x:.2} {y:.2} {z:.2}) sectors {:?} {}",
                p.id, p.flags, p.scale, p.sectors, p.path
            );
        }
        if dressing.props.len() > SHOWN {
            println!("    … {} more", dressing.props.len() - SHOWN);
        }
    }
    result
}

/// The `terrain:` mode.
fn terrain(fs: &FileSystem, spec: &str) -> ExitCode {
    use openstar_vfs::area;

    if let Some((map, point)) = spec.split_once('@') {
        let coords: Vec<f32> = point.split(',').filter_map(|v| v.trim().parse().ok()).collect();
        let [x, z] = coords[..] else {
            eprintln!("usage: terrain:<map asset>@<x>,<z>");
            return ExitCode::FAILURE;
        };
        match area::terrain_height(fs, map, x, z) {
            Some(h) => println!("height at ({x}, {z}) = {h:.3}"),
            None => println!("no terrain at ({x}, {z})"),
        }
        return ExitCode::SUCCESS;
    }

    let dir = spec.replace('\\', "/");
    let dir = dir.trim_matches('/');
    let stem = dir.rsplit('/').next().unwrap_or(dir);
    let Some(files) = fs.archive("ClientData").and_then(|a| a.list_dir(dir)) else {
        eprintln!("no map directory {dir}");
        return ExitCode::FAILURE;
    };
    let (mut tiles, mut cells, mut with_heights, mut props, mut grounded) = (0, 0, 0, 0, 0);
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for (tx, tz) in files.iter().filter_map(|f| area::parse_tile_file_name(stem, &f.name)) {
        let Some(tile) = area::load_tile(fs, spec, tx, tz) else {
            eprintln!("tile {tz:02x}{tx:02x} failed");
            continue;
        };
        tiles += 1;
        cells += tile.cells.len();
        for cell in tile.cells.iter().filter(|c| c.heights.is_some()) {
            with_heights += 1;
            for v in 0..17 * 17 {
                let h = cell.vertex_height(v % 17, v / 17).unwrap();
                lo = lo.min(h);
                hi = hi.max(h);
            }
        }
        for p in &tile.props {
            let [x, y, z] = p.position;
            let local = (x - area::tile_origin(tx), z - area::tile_origin(tz));
            if let Some(h) = tile.height_at(local.0, local.1) {
                props += 1;
                grounded += usize::from((h - y).abs() < 1.0);
            }
        }
    }
    println!("{tiles} tiles, {cells} cells, {with_heights} with heights, heights {lo:.2}..{hi:.2}");
    println!("{grounded} of {props} props over terrain are within 1 unit of it");
    ExitCode::SUCCESS
}

/// The `i3:` mode: what a structure's index or a sector file holds.
fn structure(fs: &FileSystem, path: &str) -> ExitCode {
    use openstar_vfs::i3::{Sector, Structure};

    let bytes = match fs.read(path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("read {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    if bytes.starts_with(b"FEDS") {
        match Sector::parse(&bytes) {
            Ok(s) => print_sector(&s),
            Err(e) => {
                eprintln!("parse {path}: {e}");
                return ExitCode::FAILURE;
            }
        }
        return ExitCode::SUCCESS;
    }
    let s = match Structure::parse(&bytes) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("parse {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    println!("structure, bounds {:.2?} to {:.2?}", s.min, s.max);
    println!("{} sectors", s.sectors.len());
    for (i, r) in s.sectors.iter().enumerate() {
        let file = s.sector_path(path, i).unwrap_or_default();
        let found = if fs.find(&file).is_some() { "" } else { " (no such file)" };
        println!("  {i} {:?} exterior {} {:.2?} to {:.2?}: {file}{found}", r.name, r.exterior, r.min, r.max);
    }
    for look in &s.looks {
        println!("look {:?}: {} materials, {} textures", look.name, look.materials.len(), look.textures.len());
        for (i, m) in look.materials.iter().enumerate() {
            println!("  {i} flags {:#x} combine {} blend {} light {:?}", m.flags, m.combine, m.blend, m.light_ids);
            for l in &m.layers {
                let path = |t: Option<usize>| t.map_or("-", |t| look.textures[t].path.as_str());
                println!(
                    "      {} | {} uv mode {} sources {:?}",
                    path(l.texture_a), path(l.texture_b), l.uv_mode, l.sources
                );
            }
        }
    }
    println!("{} portals", s.portals.len());
    for (i, p) in s.portals.iter().enumerate() {
        println!(
            "  {i} {:?} {} -> {} at {:.2?} turned {:.3?}, {} points {:.2?} to {:.2?}",
            p.name, p.from, p.to, p.placement.position, p.placement.rotation, p.points.len(), p.min, p.max
        );
    }
    println!("{} props, sets {:?}", s.props.len(), s.prop_sets.iter().map(|(n, p)| (n, p.len())).collect::<Vec<_>>());
    for p in s.props.iter().take(10) {
        println!("  {} at {:.2?}: {}", p.name, p.placement.position, p.path);
    }
    println!("{} lights", s.lights.len());
    for l in s.lights.iter().take(10) {
        println!(
            "  {:?} kind {} sector {} at {:.2?} colour {:.2?} x {} falloff {:?}",
            l.name, l.kind, l.sector, l.placement.position, l.colour, l.intensity, l.falloff
        );
    }
    println!("{} attachments, {} hooks", s.attachments.len(), s.hooks.len());
    ExitCode::SUCCESS
}

fn print_sector(s: &openstar_vfs::i3::Sector) {
    println!("sector {:?}, bounds {:.2?} to {:.2?}, exterior {}", s.name, s.min, s.max, s.exterior);
    println!("sky {} zone {}", s.world_sky, s.world_zone);
    println!("{} vertices, {} triangles, {} ranges", s.vertices.len(), s.triangles.len(), s.ranges.len());
    for (i, r) in s.ranges.iter().enumerate() {
        println!(
            "  {i} flags {} material {:?} only layer {:?} uv1 {:?} indices {}+{} vertices {}+{}",
            r.flags, r.material, r.only_layer, r.layer_uses_uv1, r.start_index, r.index_count, r.start_vertex,
            r.vertex_count
        );
    }
    println!("ranges in each look {:?}", s.looks.iter().map(Vec::len).collect::<Vec<_>>());
    println!("portals out {:?} in {:?}", s.portals_out, s.portals_in);
    println!("{} lights, props {:?}", s.lights.len(), s.prop_sets.iter().map(Vec::len).collect::<Vec<_>>());
    for v in s.vertices.iter().take(5) {
        println!(
            "  {:.3?} n {:.2?} t {:.2?} b {:.2?} uv {:?} {:?} colour {:?} weights {:?}",
            v.position, v.normal, v.tangent, v.bitangent, v.uv0, v.uv1, v.colour, v.blend_weights
        );
    }
}
