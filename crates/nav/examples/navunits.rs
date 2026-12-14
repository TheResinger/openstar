//! navunits: units against a baked grid (`.nav`): per unit, the gap down to the walkable floor of its own column
//! and to the nearest standing spot (a walkable floor of a component of at least 1,000
//! cells within 5 m sideways, at most 6 m over the unit: a player stands on the pod a switch is set in), and its distance.
//! usage: navunits <file.nav> <units.tsv: id x y z ...>   -> id own_gap stand_gap stand_dist (NONE: no floor)
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = openstar_nav::Nav::from_bytes(std::fs::read(&a[0]).expect("nav")).expect("nav");
    let (comp, cells) = n.components();
    for l in std::fs::read_to_string(&a[1]).expect("units").lines() {
        let p: Vec<&str> = l.split('\t').collect();
        let f = |i: usize| p[i].parse::<f32>().unwrap_or(f32::NAN);
        let (x, y, z) = (f(1), f(2), f(3));
        let own = n.cell_at(x, z).and_then(|(t, c)| n.floors(&t, c).filter(|g| g.walkable() && g.top <= y + 2.0).map(|g| g.top).reduce(f32::max));
        let mut best: Option<(f32, f32)> = None; // (vertical gap, horizontal distance)
        for dz in -5..=5 {
            for dx in -5..=5 {
                let (px, pz) = (x + dx as f32, z + dz as f32);
                let d = ((dx * dx + dz * dz) as f32).sqrt();
                if d > 5.0 {
                    continue;
                }
                let Some((t, c)) = n.cell_at(px, pz) else { continue };
                for g in n.floors(&t, c) {
                    if !g.walkable() || g.region == openstar_nav::grid::NO_REGION || g.top > y + 6.0 {
                        continue;
                    }
                    if cells[comp[(t.first_region + g.region as u32) as usize] as usize] < 1000 {
                        continue;
                    }
                    let gap = (y - g.top).abs();
                    if best.is_none_or(|b| (gap, d) < b) {
                        best = Some((gap, d));
                    }
                }
            }
        }
        let fmt = |v: Option<f32>| v.map_or("NONE".to_string(), |v| format!("{v:.1}"));
        println!("{}\t{}\t{}\t{}", p[0], fmt(own.map(|o| y - o)), fmt(best.map(|b| b.0)), fmt(best.map(|b| b.1)));
    }
}
