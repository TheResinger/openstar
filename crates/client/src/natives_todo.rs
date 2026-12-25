//! Dev tool: `openstar --gen-natives-todo <out.md>` writes `docs/LUA_NATIVES_TODO.md`, the client's library natives as a
//! roadmap: each one ticked when `openstar-lua` builds it, with how often the stock in-game addons name it.
//!
//! The runtime is built as the in-game UI builds it (`ingame_ui::register_ingame_libs`), with no server and no
//! addons loaded, and every catalogue library is `require`d so that each native left unbuilt is made
//! (`openstar_lua::catalog::unimplemented` records them). The uses are a text scan of the stock in-game addons'
//! scripts (`ingame_ui::stock_addon_folders`, minus PreGame, external-tool and options-screen addons): `Lib.Name`
//! not preceded by a name character, `.` or `:`, outside `--` comments. Names built at runtime are missed.
//! The in-game globals (`_G`) are counted the same way, by their bare names. The methods of the game's object classes
//! (`Game.Quest`, ...) are counted as `:Name(`, which does not say of which class: a name that several classes have
//! is counted for each. A method is built when `openstar-lua`'s handle for the class has it as more than an error
//! naming it (`openstar_lua::catalog::method_built`). The windows' classes (`Apollo.*`) are not listed.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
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

/// How many times `name` is called as a method (`:name(`) in `text`.
fn count_calls(text: &str, name: &str) -> usize {
    let bytes = text.as_bytes();
    text.match_indices(name)
        .filter(|&(i, _)| i > 0 && bytes[i - 1] == b':' && text[i + name.len()..].trim_start().starts_with('('))
        .count()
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
#[derive(Clone)]
struct Native {
    name: &'static str,
    addr: u64,
    built: bool,
    uses: usize,
    addons: BTreeSet<String>,
}

/// The natives of each library, or the methods of each class.
type Table = BTreeMap<&'static str, Vec<Native>>;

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

    let count = |of: &dyn Fn(&str) -> usize| {
        let mut uses = 0;
        let mut addons = BTreeSet::new();
        for (addon, text) in &scripts {
            let n = of(text);
            if n > 0 {
                uses += n;
                addons.insert(addon.clone());
            }
        }
        (uses, addons)
    };
    let mut by_lib: Table = BTreeMap::new();
    for def in libs.iter().filter(|d| !d.functions.is_empty()) {
        let rows = by_lib.entry(def.name).or_default();
        for &(name, addr) in def.functions {
            let full = format!("{}.{name}", def.name);
            let (uses, addons) = count(&|text| count_uses(text, &full));
            rows.push(Native { name, addr, built: !unbuilt.contains(&full), uses, addons });
        }
    }
    let mut globals = Vec::new();
    for (name, addr) in openstar_lua::catalog::ingame_globals() {
        let (uses, addons) = count(&|text| count_uses(text, name));
        globals.push(Native { name, addr, built: !unbuilt.contains(&format!("_G.{name}")), uses, addons });
    }
    let mut classes: Table = BTreeMap::new();
    for &(class, methods) in openstar_lua::catalog::object_classes() {
        let rows = classes.entry(class).or_default();
        for &(name, addr) in methods {
            let built = openstar_lua::catalog::method_built(runtime.lua(), class, name, addr);
            let built = built.map_err(|e| anyhow::anyhow!("{class}:{name}: {e}"))?.unwrap_or(false);
            let (uses, addons) = count(&|text| count_calls(text, name));
            rows.push(Native { name, addr, built, uses, addons });
        }
    }
    std::fs::write(out, render(&by_lib, &globals, &classes)).with_context(|| format!("writing {}", out.display()))?;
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

/// "`built` of `n` `what` built; ... the stock addons name", for a line of the coverage.
fn coverage<'a>(natives: impl Iterator<Item = &'a Native>, what: &str) -> String {
    let all: Vec<&Native> = natives.collect();
    let built = all.iter().filter(|n| n.built).count();
    let used: Vec<_> = all.iter().filter(|n| n.uses > 0).collect();
    let used_built = used.iter().filter(|n| n.built).count();
    format!("{built} of {} {what} built; {used_built} of the {} the stock addons name", all.len(), used.len())
}

/// The table of natives not built that the stock addons name, most often first, each called as `name` gives it.
fn render_todo(s: &mut String, table: &Table, name: &dyn Fn(&str, &str) -> String) {
    let mut todo: Vec<(&str, &Native)> = table.iter().flat_map(|(l, v)| v.iter().map(move |n| (*l, n))).collect();
    todo.retain(|(_, n)| !n.built && n.uses > 0);
    if todo.is_empty() {
        s.push_str("None.\n");
        return;
    }
    s.push_str("| Native | Client | Uses | Addons |\n|---|---|---|---|\n");
    todo.sort_by(|a, b| b.1.uses.cmp(&a.1.uses).then(a.0.cmp(b.0)).then(a.1.name.cmp(b.1.name)));
    for (lib, n) in todo {
        let _ = writeln!(s, "| `{}` | `FUN_{:x}` | {} | {} |", name(lib, n.name), n.addr, n.uses, addon_list(&n.addons));
    }
}

fn render_rows(s: &mut String, title: &str, rows: &[Native]) {
    let done = rows.iter().filter(|n| n.built).count();
    let _ = writeln!(s, "### {title}  ({done}/{} built)\n", rows.len());
    s.push_str("| | Native | Client | Uses | Addons |\n|---|---|---|---|---|\n");
    for n in rows {
        let tick = if n.built { "[x]" } else { "[ ]" };
        let uses = if n.uses > 0 { n.uses.to_string() } else { String::new() };
        let _ = writeln!(s, "| {tick} | `{}` | `FUN_{:x}` | {uses} | {} |", n.name, n.addr, addon_list(&n.addons));
    }
    s.push('\n');
}

fn render(by_lib: &Table, globals: &[Native], classes: &Table) -> String {
    let mut s = String::new();
    s.push_str("# Lua library natives to implement\n\n");
    s.push_str(
        "> Generated by `cargo run -p openstar-client -- --gen-natives-todo docs/LUA_NATIVES_TODO.md` from the catalogue\n\
         > (`crates/lua/src/generated/lua_libs.rs`, every library the client registers in game) and the stock\n\
         > in-game addons in the game data. A native is unticked while `openstar-lua` registers it as an error naming\n\
         > it (`catalog::unimplemented`); a ticked one is built, though it may still raise for states it does not\n\
         > model yet (see `docs/LUA_API.md`). **Uses** counts `Lib.Name` in the stock addons' scripts (a text scan:\n\
         > names built at runtime are missed), a global by its bare name, and an object method as `:Name(`: the scan\n\
         > cannot tell whose method it is, so a name several classes have is counted for each, and may be another's.\n\
         > The windows' classes (`Apollo.*`) are not listed. Do not edit by hand: regenerate after building natives.\n\n",
    );
    s.push_str("**Coverage:**\n\n");
    let _ = writeln!(s, "- {}.", coverage(by_lib.values().flatten(), "library natives"));
    let _ = writeln!(s, "- {}.", coverage(globals.iter(), "in-game globals"));
    let _ = writeln!(s, "- {}.\n", coverage(classes.values().flatten(), "object methods"));
    s.push_str("Legend: `[x]` built · `[ ]` not yet.\n\n---\n\n");

    s.push_str("## Used, not built yet\n\nThe unbuilt natives the stock addons name, most often first.\n\n### Libraries\n\n");
    render_todo(&mut s, by_lib, &|lib, name| format!("{lib}.{name}"));
    s.push_str("\n### Globals\n\n");
    render_todo(&mut s, &BTreeMap::from([("_G", globals.to_vec())]), &|_, name| name.to_owned());
    let mut having: HashMap<&str, usize> = HashMap::new();
    for n in classes.values().flatten() {
        *having.entry(n.name).or_default() += 1;
    }
    for (own, title) in [(true, "that no other class has"), (false, "that several classes have")] {
        let _ = write!(s, "\n### Object methods {title}\n\n");
        let of = |v: &Vec<Native>| v.iter().filter(|n| (having[n.name] == 1) == own).cloned().collect();
        let some = classes.iter().map(|(c, v)| (*c, of(v))).collect();
        render_todo(&mut s, &some, &|class, name| format!("{class}:{name}"));
    }
    s.push_str("\n---\n\n## By library\n\n");
    for (lib, rows) in by_lib {
        render_rows(&mut s, lib, rows);
    }
    s.push_str("---\n\n## In-game globals\n\n");
    render_rows(&mut s, "_G", globals);
    s.push_str("---\n\n## By object class\n\n");
    for (class, rows) in classes {
        render_rows(&mut s, class, rows);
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

    #[test]
    fn methods_are_counted_where_they_are_called() {
        let src = "q:GetX() q:GetXY() q.GetX() q:GetX (1) GetX() if q:GetX then end";
        assert_eq!(count_calls(src, "GetX"), 2);
    }

    #[test]
    fn a_method_that_only_raises_is_not_built() {
        let lua = LuaRuntime::new().unwrap();
        let built = |class, name, addr| openstar_lua::catalog::method_built(lua.lua(), class, name, addr).unwrap();
        assert_eq!(built("Game.Quest", "Share", 0x140668520), Some(true));
        assert_eq!(built("Game.Quest", "GetGroup", 0x1406633a0), Some(false));
        assert_eq!(built("Game.Quest", "NoSuchMethod", 1), Some(false));
        assert_eq!(built("Game.Residence", "GetId", 1), None);
    }
}
