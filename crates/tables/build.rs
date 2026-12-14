// Generates the typed readers into OUT_DIR/generated.rs.
// WS_TBL_DIR set  -> from every .tbl in that directory (the client's own tables; never committed).
// WS_TBL_DIR unset -> from the hand-written fixtures in crates/tables/fixtures (our own invented data).
#[path = "src/format.rs"]
#[allow(dead_code)]
mod format;
#[path = "src/codegen.rs"]
#[allow(dead_code)]
mod codegen;

use std::path::PathBuf;

fn main() {
    println!("cargo:rustc-check-cfg=cfg(client_tables)");
    println!("cargo:rerun-if-env-changed=WS_TBL_DIR");
    println!("cargo:rerun-if-changed=src/format.rs");
    println!("cargo:rerun-if-changed=src/codegen.rs");
    println!("cargo:rerun-if-changed=fixtures");
    let (dir, from_env) = match std::env::var_os("WS_TBL_DIR") {
        Some(d) if !d.is_empty() => (PathBuf::from(d), true),
        _ => (PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("fixtures"), false),
    };
    println!("cargo:rerun-if-changed={}", dir.display());
    if from_env {
        println!("cargo:rustc-cfg=client_tables");
    }
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("WS_TBL_DIR {}: {e}", dir.display()))
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "tbl"))
        .collect();
    files.sort();
    if from_env {
        // the fixture's module is always present so the fixture tests compile in both modes
        files.push(PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("fixtures/FixtureThing.tbl"));
    }
    let mut tables = Vec::new();
    for f in &files {
        match format::Tbl::open(f) {
            Ok(t) => tables.push(t),
            Err(e) => panic!("{}: {e}", f.display()),
        }
    }
    // Name order, so the output is stable.
    tables.sort_by(|a, b| a.name.cmp(&b.name));
    let mut code = codegen::all(&tables);
    code.push_str(&format!("/// True when generated from WS_TBL_DIR rather than the fixtures.\npub const FROM_CLIENT_TABLES: bool = {from_env};\n"));
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("generated.rs");
    std::fs::write(out, code).unwrap();
}
