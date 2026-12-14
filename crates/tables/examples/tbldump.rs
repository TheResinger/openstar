//! Dump rows of a client table: `tbldump <Table> [id|col=value ...]` (WS_TBL_DIR). Columns print as `name=value`
//! (floats as numbers, strings quoted). With no filter it prints the columns only.
use openstar_tables::format::{ColType, Tbl};

/// The client's text table (`en-US.bin`): 96-byte header (u32 x 4, then u64 x 10: record count at +64, record offset at
/// +72, string length in UTF-16 units at +80, string offset at +88, both after the header), records of (u32 id, u32
/// offset in UTF-16 units), NUL-terminated UTF-16LE strings.
fn text(dir: &str, ids: &[u32], find: Option<&str>) {
    let d = std::fs::read(format!("{dir}/en-US.bin")).expect("en-US.bin");
    let u64_at = |o: usize| u64::from_le_bytes(d[o..o + 8].try_into().unwrap()) as usize;
    let u32_at = |o: usize| u32::from_le_bytes(d[o..o + 4].try_into().unwrap());
    let (rc, ro, so) = (u64_at(64), u64_at(72), u64_at(88));
    let sbase = 96 + so;
    for i in 0..rc {
        let r = 96 + ro + i * 8;
        let id = u32_at(r);
        if find.is_none() && !ids.contains(&id) {
            continue;
        }
        let mut at = sbase + u32_at(r + 4) as usize * 2;
        let mut u = Vec::new();
        while at + 1 < d.len() {
            let v = u16::from_le_bytes([d[at], d[at + 1]]);
            if v == 0 {
                break;
            }
            u.push(v);
            at += 2;
        }
        let t = String::from_utf16_lossy(&u).replace('\n', "\\n");
        if find.is_some_and(|f| t.to_lowercase() != f.to_lowercase()) {
            continue;
        }
        println!("{id}\t{t}");
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let dir = std::env::var("WS_TBL_DIR").expect("WS_TBL_DIR");
    if a[0] == "@text" {
        text(&dir, &a[1..].iter().map(|x| x.parse().unwrap()).collect::<Vec<u32>>(), None);
        return;
    }
    if a[0] == "@find" {
        // ids of the texts that equal (case-insensitively) the argument
        text(&dir, &[], Some(&a[1]));
        return;
    }
    let t = Tbl::open(format!("{dir}/{}.tbl", a[0])).expect("open");
    if a.len() == 1 {
        for c in &t.columns {
            println!("{} {:?}", c.name, c.ty);
        }
        println!("rows {}", t.row_count);
        return;
    }
    let mut filters: Vec<(usize, String)> = Vec::new();
    let mut id = None;
    for f in &a[1..] {
        match f.split_once('=') {
            Some((c, v)) => filters.push((t.column_index(c).unwrap_or_else(|| panic!("no column {c}")), v.to_string())),
            None => id = Some(f.parse::<u32>().unwrap()),
        }
    }
    let cell = |r: usize, c: usize| -> String {
        match t.columns[c].ty {
            ColType::U32 => t.u32(r, c).to_string(),
            ColType::F32 => format!("{}", t.f32(r, c)),
            ColType::Bool => (t.u32(r, c) != 0).to_string(),
            ColType::U64 => t.u64(r, c).to_string(),
            ColType::Str => format!("{:?}", t.str(r, c)),
        }
    };
    for r in 0..t.row_count {
        if let Some(i) = id {
            if t.row_of_id(i) != Some(r) {
                continue;
            }
        }
        if !filters.iter().all(|(c, v)| cell(r, *c) == *v) {
            continue;
        }
        let parts: Vec<String> = (0..t.columns.len()).filter(|&c| cell(r, c) != "0" && cell(r, c) != "false" && cell(r, c) != "\"\"").map(|c| format!("{}={}", t.columns[c].name, cell(r, c))).collect();
        println!("{}", parts.join(" "));
    }
}
