//! Writes `$OUT_DIR/source_literals.rs`: the name-like string literals of the crates that fire Apollo events, which
//! `events_todo.rs` reads to say which events Openstar fires. And gives the Windows program its icon.

#[path = "src/source_literals.rs"]
mod source_literals;

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

/// The sources left out: the generated catalogues name things that nothing fires, tests fire what they like, and the
/// roadmap generators must not count their own words.
fn skipped(name: &str) -> bool {
    matches!(name, "generated" | "tests" | "tests.rs" | "events_todo.rs" | "natives_todo.rs" | "source_literals.rs")
        || name.ends_with("_tests.rs")
}

fn scan(dir: &Path, out: &mut BTreeSet<String>) {
    for entry in std::fs::read_dir(dir).expect("a source folder").flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if skipped(&name) {
            continue;
        }
        if path.is_dir() {
            scan(&path, out);
        } else if name.ends_with(".rs") {
            source_literals::collect(&std::fs::read_to_string(&path).expect("a source file"), out);
        }
    }
}

/// `ico` as the compiled resource file the linker takes: each picture, then the group of them that is the icon. Made here
/// because the resource compiler is a part of the Windows SDK that not everyone has, and the format is a few numbers.
fn icon_resource(ico: &[u8]) -> Vec<u8> {
    const RT_ICON: u16 = 3;
    const RT_GROUP_ICON: u16 = 14;
    let count = u16::from_le_bytes([ico[4], ico[5]]);
    let number = |at: usize| u32::from_le_bytes(ico[at..at + 4].try_into().expect("four bytes")) as usize;
    let mut out = Vec::new();
    let mut add = |kind: u16, id: u16, data: &[u8]| {
        out.extend((data.len() as u32).to_le_bytes());
        out.extend(32u32.to_le_bytes());
        // The type and the name, as numbers.
        for v in [0xffff, kind, 0xffff, id] {
            out.extend(v.to_le_bytes());
        }
        // The data's version, the memory flags (moveable, discardable), the language (US English), and two more versions.
        let (flags, language) = (0x1010u16, 0x0409u16);
        out.extend(0u32.to_le_bytes());
        out.extend(flags.to_le_bytes());
        out.extend(language.to_le_bytes());
        out.extend([0; 8]);
        out.extend(data);
        out.resize(out.len().next_multiple_of(4), 0);
    };
    // The empty one a 32-bit file begins with.
    add(0, 0, &[]);
    let mut group = ico[..6].to_vec();
    for i in 0..count {
        let entry = 6 + 16 * i as usize;
        let (length, at) = (number(entry + 8), number(entry + 12));
        add(RT_ICON, i + 1, &ico[at..at + length]);
        // As in the file, but for the picture's id in place of where it is.
        group.extend(&ico[entry..entry + 12]);
        group.extend((i + 1).to_le_bytes());
    }
    add(RT_GROUP_ICON, 1, &group);
    out
}

fn main() {
    let mut literals = BTreeSet::new();
    for dir in ["src", "../lua/src", "../ui/src"] {
        println!("cargo:rerun-if-changed={dir}");
        scan(Path::new(dir), &mut literals);
    }
    println!("cargo:rerun-if-changed=build.rs");
    let mut out = String::from("/// Sorted, for a binary search.\nstatic SOURCE_LITERALS: &[&str] = &[\n");
    for l in &literals {
        let _ = writeln!(out, "    {l:?},");
    }
    out.push_str("];\n");
    let dir = std::env::var("OUT_DIR").expect("OUT_DIR");
    std::fs::write(Path::new(&dir).join("source_literals.rs"), out).expect("writing the literals");

    let icon = "assets/icon/openstar.ico";
    println!("cargo:rerun-if-changed={icon}");
    let target = |of: &str| std::env::var(format!("CARGO_CFG_TARGET_{of}")).unwrap_or_default();
    if target("OS") == "windows" && target("ENV") == "msvc" {
        let res = Path::new(&dir).join("icon.res");
        std::fs::write(&res, icon_resource(&std::fs::read(icon).expect("the icon"))).expect("writing the icon");
        println!("cargo:rustc-link-arg-bins={}", res.display());
    }
}
