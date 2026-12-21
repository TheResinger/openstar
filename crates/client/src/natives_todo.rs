//! Dev tool: `openstar --gen-natives-todo <out.md>` writes `docs/LUA_NATIVES_TODO.md`, the client's library natives as a
//! roadmap: each one ticked when `openstar-lua` builds it, with how often the stock in-game addons name it.
//!
//! The runtime is built as the in-game UI builds it (`ingame_ui::register_ingame_libs`), with no server and no
//! addons loaded, and every catalogue library is `require`d so that each native left unbuilt is made
//! (`openstar_lua::catalog::unimplemented` records them). The uses are a text scan of the stock in-game addons'
//! scripts (`ingame_ui::stock_addon_folders`, minus PreGame, external-tool and options-screen addons): `Lib.Name`
//! not preceded by a name character, `.` or `:`, outside `--` comments. Names built at runtime are missed.
//! Object methods (`Unit:GetName`, ...) are not listed: their classes are not in the catalogue's library table.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write as _;
use std::rc::Rc;
use std::sync::Arc;
use std::{cell::RefCell, path::Path};

use anyhow::Context as _;
use openstar_lua::{GameInfo, LuaRuntime};
use openstar_lua::openstar_ui::{UiFiles, WindowTree};
use openstar_vfs::FileSystem;

use crate::lua_host::{load_ui_resources, read_ui_file};

/// The stock in-game addons' scripts, by addon folder, with `--` comments removed.
fn stock_scripts(fs: &FileSystem) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for folder in crate::ingame_ui::stock_addon_folders(fs) {
        let Some(bytes) = read_ui_file(fs, &format!("{folder}/toc.xml")) else { continue };
        let Ok(toc) = openstar_lua::addon::parse_toc(&bytes) else { continue };
        if toc.front_end_screen || toc.external_tool || toc.options_screen {
            continue;
        }
        let name = folder.rsplit('/').next().unwrap_or(&folder).to_string();
        for script in &toc.scripts {
            let Some(src) = read_ui_file(fs, &format!("{folder}/{script}")) else { continue };
            out.push((name.clone(), strip_comments(&String::from_utf8_lossy(&src))));
        }
    }
    out
}

/// `src` without its `--` comments (line and `--[[ ]]` block). Strings are not tracked, so a `--` inside one cuts
/// the rest of its line; the scan only counts names, which that rarely hides.
fn strip_comments(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let mut rest = src;
    while let Some(i) = rest.find("--") {
        out.push_str(&rest[..i]);
        let after = &rest[i + 2..];
        if let Some(block) = after.strip_prefix("[[") {
            rest = block.find("]]").map_or("", |j| &block[j + 2..]);
        } else {
            rest = after.find('\n').map_or("", |j| &after[j..]);
        }
    }
    out.push_str(rest);
    out
}

fn is_name_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// How many times `needle` (`Lib.Name`) appears in `text` as a whole name.
fn count_uses(text: &str, needle: &str) -> usize {
    let bytes = text.as_bytes();
    text.match_indices(needle)
        .filter(|&(i, _)| {
            let before = i.checked_sub(1).map(|j| bytes[j]);
            let after = bytes.get(i + needle.len()).copied();
            !before.is_some_and(|c| is_name_char(c) || c == b'.' || c == b':') && !after.is_some_and(is_name_char)
        })
        .count()
}

/// One native's row.
struct Native {
    name: &'static str,
    addr: u64,
    built: bool,
    uses: usize,
    addons: BTreeSet<String>,
}

pub(crate) fn generate(fs: Arc<FileSystem>, out: &Path) -> anyhow::Result<()> {
    let mut runtime = LuaRuntime::new().map_err(|e| anyhow::anyhow!("Lua runtime: {e}"))?;
    let res = load_ui_resources(&fs, &mut |line| log::info!("{line}"));
    let tree = Rc::new(RefCell::new(WindowTree::new(crate::ingame_ui::INGAME_STRATA)));
    let files: Rc<dyn UiFiles> = Rc::new(crate::lua_host::VfsFiles(Arc::clone(&fs)));
    runtime.attach_ui(tree, Rc::new(RefCell::new(res)), files);
    let units = Rc::new(crate::units::load(Some(&*fs)));
    crate::ingame_ui::register_ingame_libs(&mut runtime, &fs, units, Rc::new(GameInfo::default()), Rc::new(crate::units::items(Some(&fs))));
    let libs = openstar_lua::catalog::libs();
    for def in libs {
        // A preloaded library makes its natives when first required; the others are globals already.
        let _ = runtime.eval("natives_todo", &format!("pcall(require, {:?})", def.name));
    }
    let unbuilt: HashSet<String> = runtime.unbuilt_natives().into_iter().collect();
    let scripts = stock_scripts(&fs);
    log::info!("{} stock script(s) scanned", scripts.len());

    let mut by_lib: BTreeMap<&'static str, Vec<Native>> = BTreeMap::new();
    for def in libs.iter().filter(|d| !d.functions.is_empty()) {
        let rows = by_lib.entry(def.name).or_default();
        for &(name, addr) in def.functions {
            let full = format!("{}.{name}", def.name);
            let mut uses = 0;
            let mut addons = BTreeSet::new();
            for (addon, text) in &scripts {
                let n = count_uses(text, &full);
                if n > 0 {
                    uses += n;
                    addons.insert(addon.clone());
                }
            }
            rows.push(Native { name, addr, built: !unbuilt.contains(&full), uses, addons });
        }
    }
    std::fs::write(out, render(&by_lib)).with_context(|| format!("writing {}", out.display()))?;
    println!("wrote {}", out.display());
    Ok(())
}

fn addon_list(addons: &BTreeSet<String>) -> String {
    const MAX: usize = 6;
    let mut s = addons.iter().take(MAX).cloned().collect::<Vec<_>>().join(", ");
    if addons.len() > MAX {
        let _ = write!(s, ", +{}", addons.len() - MAX);
    }
    s
}

fn render(by_lib: &BTreeMap<&'static str, Vec<Native>>) -> String {
    let all: Vec<(&str, &Native)> = by_lib.iter().flat_map(|(l, v)| v.iter().map(move |n| (*l, n))).collect();
    let built = all.iter().filter(|(_, n)| n.built).count();
    let used: Vec<_> = all.iter().filter(|(_, n)| n.uses > 0).collect();
    let used_built = used.iter().filter(|(_, n)| n.built).count();
    let mut s = String::new();
    s.push_str("# Lua library natives to implement\n\n");
    s.push_str(
        "> Generated by `cargo run -p openstar-client -- --gen-natives-todo docs/LUA_NATIVES_TODO.md` from the catalogue\n\
         > (`crates/lua/src/generated/lua_libs.rs`, every library the client registers in game) and the stock\n\
         > in-game addons in the game data. A native is unticked while `openstar-lua` registers it as an error naming\n\
         > it (`catalog::unimplemented`); a ticked one is built, though it may still raise for states it does not\n\
         > model yet (see `docs/LUA_API.md`). **Uses** counts `Lib.Name` in the stock addons' scripts (a text scan:\n\
         > names built at runtime are missed). Object methods (`Unit:`, `Window:`, ...) are not listed. Do not edit by\n\
         > hand: regenerate after building natives.\n\n",
    );
    let _ = writeln!(
        s,
        "**Coverage:** {built} of {} library natives built; {used_built} of the {} the stock addons name.\n",
        all.len(),
        used.len()
    );
    s.push_str("Legend: `[x]` built · `[ ]` not yet.\n\n---\n\n");

    s.push_str("## Most used, not built yet\n\nThe unbuilt natives the stock addons name most often.\n\n");
    s.push_str("| Native | Client | Uses | Addons |\n|---|---|---|---|\n");
    let mut todo: Vec<_> = used.iter().filter(|(_, n)| !n.built).collect();
    todo.sort_by(|a, b| b.1.uses.cmp(&a.1.uses).then(a.0.cmp(b.0)).then(a.1.name.cmp(b.1.name)));
    for (lib, n) in todo.iter().take(50) {
        let _ = writeln!(s, "| `{lib}.{}` | `FUN_{:x}` | {} | {} |", n.name, n.addr, n.uses, addon_list(&n.addons));
    }
    s.push_str("\n---\n\n## By library\n\n");
    for (lib, rows) in by_lib {
        let done = rows.iter().filter(|n| n.built).count();
        let _ = writeln!(s, "### {lib}  ({done}/{} built)\n", rows.len());
        s.push_str("| | Native | Client | Uses | Addons |\n|---|---|---|---|---|\n");
        for n in rows {
            let tick = if n.built { "[x]" } else { "[ ]" };
            let uses = if n.uses > 0 { n.uses.to_string() } else { String::new() };
            let _ = writeln!(s, "| {tick} | `{}` | `FUN_{:x}` | {uses} | {} |", n.name, n.addr, addon_list(&n.addons));
        }
        s.push('\n');
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_are_whole_names_outside_comments() {
        let src = strip_comments("GameLib.GetX() -- GameLib.GetX()\nx.GameLib.GetX() GameLib.GetXY()\n--[[ GameLib.GetX ]] GameLib.GetX");
        assert_eq!(count_uses(&src, "GameLib.GetX"), 2);
    }
}
