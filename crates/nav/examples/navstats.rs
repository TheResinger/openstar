//! navstats: the byte breakdown of baked `.nav` files (navtool stats reads packs).
//! usage: cargo run --release -p nav --example navstats -- <file.nav>...
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.first().is_some_and(|s| s == "col") {
        // navstats col <file.nav> x z [x z ...]: every floor of those columns
        let n = openstar_nav::Nav::from_bytes(std::fs::read(&a[1]).expect("read")).expect("nav");
        let (comp, cells) = n.components();
        for xz in a[2..].chunks(2) {
            let (x, z): (f32, f32) = (xz[0].parse().unwrap(), xz[1].parse().unwrap());
            let Some((t, c)) = n.cell_at(x, z) else { continue };
            let fl: Vec<String> = n.floors(&t, c).map(|f| format!("{:.2}..{:.2}{}{}", f.top, f.ceil, if f.walkable() { " w" } else { "" },
                if f.region == openstar_nav::grid::NO_REGION { String::new() } else { format!(" c{}", cells[comp[(t.first_region + f.region as u32) as usize] as usize]) })).collect();
            println!("({x}, {z}) ground {:?} complex {}: {}", n.ground(x, z), n.is_complex(&t, c), fl.join(" | "));
        }
        return;
    }
    if a.first().is_some_and(|s| s == "comp") {
        // navstats comp <file.nav>...: walkable cells by component size; terrain cells outside the largest component
        for p in &a[1..] {
            let n = openstar_nav::Nav::from_bytes(std::fs::read(p).expect("read")).expect("nav");
            let (comp, cells) = n.components();
            let big = (0..cells.len()).max_by_key(|&k| cells[k]).unwrap_or(0) as u32;
            let (mut tot, mut inbig, mut small, mut terr, mut terr_out) = (0u64, 0u64, 0u64, 0u64, 0u64);
            for tz in 0..n.h as i32 {
                for tx in 0..n.w as i32 {
                    let Some(t) = n.tile(tx, tz) else { continue };
                    for c in 0..1024 {
                        let cx = n.is_complex(&t, c);
                        for f in n.floors(&t, c) {
                            if !f.walkable() || f.region == openstar_nav::grid::NO_REGION { continue; }
                            let k = comp[(t.first_region + f.region as u32) as usize];
                            tot += 1;
                            if k == big { inbig += 1 } else if cells[k as usize] < 1000 { small += 1 }
                            if !cx { terr += 1; if k != big { terr_out += 1 } }
                        }
                    }
                }
            }
            println!("{p}: walkable {tot}, in the largest component {inbig} ({:.1} %), in components under 1000 cells {small}; terrain cells {terr}, outside the largest {terr_out} ({:.2} %)", 100.0 * inbig as f64 / tot as f64, 100.0 * terr_out as f64 / terr as f64);
        }
        return;
    }
    for p in a {
        let b = std::fs::read(&p).expect("read");
        let n = openstar_nav::Nav::from_bytes(b).expect("nav");
        let d = n.breakdown();
        let mb = |v: usize| v as f64 / 1048576.0;
        println!("{p}: {:.1} MB, {} regions, {} edges", mb(n.byte_len()), n.regions, n.edges);
        println!("  MB: header+index {:.2} tile headers {:.2} heights {:.2} class maps {:.2} region maps {:.2} complex dirs {:.2} entries {:.2} regions {:.2} edges {:.2} padding {:.2}",
            mb(d.header_index), mb(d.tile_headers), mb(d.heights), mb(d.class_maps), mb(d.region_maps), mb(d.complex_dirs), mb(d.entries), mb(d.regions), mb(d.edges), mb(d.padding));
        println!("  complex columns {} floors {} ({:.2} a column), walkable {}, gaps < 0.5 m {}, gaps < 2 m {}, bottoms on the terrain {}",
            d.complex_columns, d.floors, d.floors as f64 / d.complex_columns.max(1) as f64, d.walkable_floors, d.thin_gaps, d.low_gaps, d.terrain_floors);
        println!("  floors a column: {:?}", d.per_column);
    }
}
