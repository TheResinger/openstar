//! Print an M3's geoset look-up table, materials and per-submesh UV bounds (dev probe).
//! usage: m3_lut <data dir> <vfs path>
fn main() {
    let mut a = std::env::args().skip(1);
    let (dir, path) = (a.next().unwrap(), a.next().unwrap());
    let fs = openstar_vfs::FileSystem::mount(&dir).unwrap();
    let m = openstar_vfs::m3::Model::parse(&fs.read(&path).unwrap()).unwrap();
    for (i, v) in m.geoset_lut.iter().enumerate() {
        println!("  geoset {i}: 0x{v:08X} key {} hi 0x{:04X}", v & 0xFFFF, v >> 16);
    }
    for (i, t) in m.textures.iter().enumerate() {
        println!("  texture {i}: {:?}", t);
    }
    for (i, mat) in m.materials.iter().enumerate() {
        println!(
            "  material {i}: type {} flags 0x{:X} blend {} combine {} (family {}) light ids {:?} layers {}",
            mat.type_id, mat.flags, mat.blend, mat.combine, mat.combine_family(), mat.light_ids, mat.layers.len()
        );
        for (k, l) in mat.layers.iter().enumerate() {
            println!(
                "    layer {k}: a {:?} b {:?} sources {:?} gates {:?} values {:?} glow colour {:?}",
                l.texture_a, l.texture_b, l.sources, l.gates, l.channel_values, l.glow_colour
            );
        }
    }
    for (i, s) in m.submeshes.iter().enumerate() {
        let vs = &m.vertices[s.start_vertex as usize..(s.start_vertex + s.vertex_count) as usize];
        let (mut lo, mut hi) = ([f32::MAX; 4], [f32::MIN; 4]);
        for v in vs {
            for (c, x) in [v.uv0[0], v.uv0[1], v.uv1[0], v.uv1[1]].into_iter().enumerate() {
                lo[c] = lo[c].min(x);
                hi[c] = hi[c].max(x);
            }
        }
        println!(
            "  submesh {i}: mat {:?} geoset {} anat {} flags 0x{:02X} verts {} idx {}+{} uv0 u {:.3}..{:.3} v {:.3}..{:.3}   uv1 u {:.3}..{:.3} v {:.3}..{:.3}",
            s.material, s.geoset_id, s.anatomy_id, s.flags, s.vertex_count, s.start_index, s.index_count, lo[0], hi[0], lo[1], hi[1], lo[2], hi[2], lo[3], hi[3]
        );
        let (mut clo, mut chi, mut wlo, mut whi) = ([255u8; 4], [0u8; 4], [255u8; 4], [0u8; 4]);
        for v in vs {
            for c in 0..4 {
                clo[c] = clo[c].min(v.colour[c]);
                chi[c] = chi[c].max(v.colour[c]);
                wlo[c] = wlo[c].min(v.blend_weights[c]);
                whi[c] = whi[c].max(v.blend_weights[c]);
            }
        }
        println!("      colour {clo:?}..{chi:?}  blend weights {wlo:?}..{whi:?}");
        let (mut plo, mut phi, mut c) = ([f32::MAX; 3], [f32::MIN; 3], [0f32; 3]);
        for v in vs { for k in 0..3 { plo[k] = plo[k].min(v.position[k]); phi[k] = phi[k].max(v.position[k]); c[k] += v.position[k] / vs.len() as f32; } }
        println!("      position {plo:.1?}..{phi:.1?} centre {c:.1?}");
    }
}
