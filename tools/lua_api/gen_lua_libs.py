#!/usr/bin/env python3
"""Generate crates/lua/src/generated/lua_libs.rs: every native Lua library's constants and function names, read from
the client's registration functions.

    python -I tools/lua_api/gen_lua_libs.py Client64/WildStar64.exe [out.rs]

The registration functions are listed in tools/lua_api/lua_lib_openers.txt. Each is emulated by luaregs
(tools/lua_api/luaregs, built here with cargo) twice: once with every GameFormula.tbl lookup (FUN_140200220) finding
its row, which names the row and field a constant reads, and once with every lookup missing, which gives the
client's fallback. Constants the registration builds from other tables' rows (Sound from SoundUIContext.tbl, ...)
cannot be read statically; they are listed as unresolved.

It also reads the in-game environment's global function arrays ({char* name, lua_CFunction} entries), which GameMgr
(FUN_1404218a0) registers as globals (GLOBAL_TABLES below), and the method tables of the game's object classes
(CLASS_TABLES, and guild_methods.txt for the one the client builds on the stack).
"""

import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TOOL = os.path.join(ROOT, "tools", "lua_api", "luaregs")
OPENERS = os.path.join(ROOT, "tools", "lua_api", "lua_lib_openers.txt")
OUT = os.path.join(ROOT, "crates", "lua", "src", "generated", "lua_libs.rs")

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pe import PE  # noqa: E402

# (Rust name, array address, entries, what registers it).
GLOBAL_TABLES = [
    ("INGAME_GLOBALS", 0x140C59AF0, 68, "GameMgr FUN_1404218a0 through FUN_1400e9c20"),
    ("INGAME_EVENT_GLOBALS", 0x140C59100, 38, "GameMgr's callback FUN_140422f30"),
]

# The object classes' method tables, {char* name, lua_CFunction} up to a null name (docs/lua_api_catalogue.md).
CLASS_TABLES = [
    ("Game.Achievement", 0x140C5D0A0),
    ("Game.CREDDExchangeOrder", 0x140C5EB30),
    ("Game.Challenges", 0x140C5C800),
    ("Game.CharacterTitle", 0x140C5EC40),
    ("Game.ChatChannel", 0x140C5CEB0),
    ("Game.CommDialog", 0x140C5F380),
    ("Game.CommodityOrder", 0x140C5D370),
    ("Game.Contract", 0x140C5D5F0),
    ("Game.Costume", 0x140C5F200),
    ("Game.CustomerSurvey", 0x140C5F030),
    ("Game.Decor", 0x140C5DC40),
    ("Game.DialogResponse", 0x140C5EE40),
    ("Game.Episode", 0x140C5ECD0),
    ("Game.GalacticArchiveArticle", 0x140C5BF20),
    ("Game.GalacticArchiveEntry", 0x140C5BE20),
    ("Game.GenericMapNode", 0x140C5D550),
    ("Game.HexGroups", 0x140C5D2F0),
    ("Game.HousingPlot", 0x140C5D7A0),
    ("Game.ICComm", 0x140C5D6E0),
    ("Game.IncidentReport", 0x140C5F140),
    ("Game.ItemAuction", 0x140C5D480),
    ("Game.ItemData", 0x140C58C00),
    ("Game.LiveEvent", 0x140C5E020),
    ("Game.MailSystem", 0x140B700B0),
    ("Game.MatchMakingEntry", 0x140C5EEC0),
    ("Game.Money", 0x140C597B0),
    ("Game.PathEpisode", 0x140C5C3E0),
    ("Game.PathMission", 0x140C5C490),
    ("Game.PetCustomization", 0x140C5DEB0),
    ("Game.PetFlair", 0x140C5DF70),
    ("Game.PublicEvent", 0x140C5CA00),
    ("Game.PublicEventObjective", 0x140C5CC30),
    ("Game.Quest", 0x140C5B8C0),
    ("Game.QuestCategory", 0x140C5D280),
    ("Game.QuestHub", 0x140C5F2F0),
    ("Game.Residence", 0x140C5D930),
    ("Game.RewardTrack", 0x140C5E160),
    ("Game.ScientistScanBotProfile", 0x140C5C050),
    ("Game.SettlerImprovement", 0x140C5C280),
    ("Game.SoldierEvent", 0x140C5C130),
    ("Game.SoldierImprovement", 0x140C5C340),
    ("Game.Spell", 0x140C5A480),
    ("Game.Unit", 0x140C5A770),
]
GUILD = os.path.join(ROOT, "tools", "lua_api", "guild_methods.txt")


def class_methods(pe):
    """{class: [(name, address)]} of every class, without the metamethods."""
    out = {}
    for cls, addr in CLASS_TABLES:
        rows = []
        while pe.u64(addr):
            name, fn = pe.cstr(pe.u64(addr)), pe.u64(addr + 8)
            assert name and pe.is_exec(fn), (cls, hex(addr), name, hex(fn))
            rows.append((name, fn))
            addr += 16
        out[cls] = rows
    lines = [line.strip() for line in open(GUILD, encoding="utf-8")]
    pairs = [line.split("=") for line in lines if line and not line.startswith("#")]
    out["Game.Guild"] = [(name, int(addr, 16)) for addr, name in pairs]
    return {c: [r for r in out[c] if not r[0].startswith("__")] for c in sorted(out)}


def openers():
    out = []
    for line in open(OPENERS, encoding="utf-8"):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        addr, label = line.split("=", 1)
        name, *flags = label.split(":")
        out.append((addr, name, flags))
    return out


def run_luaregs(exe, ops, gf_null):
    subprocess.run(["cargo", "build", "--release", "-q"], cwd=TOOL, check=True)
    binary = os.path.join(TOOL, "target", "release", "luaregs" + (".exe" if os.name == "nt" else ""))
    args = [f"{a}={n}" + (":rdx" if "rdx" in f else "") for a, n, f in ops]
    env = dict(os.environ)
    env.pop("LUAREGS_TRACE", None)
    if gf_null:
        env["LUAREGS_GF_NULL"] = "1"
    else:
        env.pop("LUAREGS_GF_NULL", None)
    r = subprocess.run([binary, exe, *args], check=True, capture_output=True, env=env)
    return json.loads(r.stdout)


def rs_str(s):
    return json.dumps(s)


def num(v):
    if isinstance(v, bool):
        raise ValueError(v)
    if isinstance(v, int) or (isinstance(v, float) and v.is_integer() and abs(v) < 1e15):
        return f"Int({int(v)})"
    return f"Num({v!r})"


FIELDS = {o: f"Int({i})" for i, o in enumerate(range(0x04, 0x18, 4))}
FIELDS.update({o: f"Float({i})" for i, o in enumerate(range(0x18, 0x2C, 4))})


def consts(found, fallback, path, unresolved, indent):
    """Rust `&[(name, Const)]` entries for one table: `found` from the found-rows pass, `fallback` from the
    missing-rows pass. Keys a table sets twice keep the last value, as Lua does."""
    items = {}
    for k, v in found.items():
        base = k.split("#dup")[0]
        fb = fallback.get(k) if isinstance(fallback, dict) else None
        items[base] = (v, fb)
    lines = []
    pad = " " * indent
    for k in sorted(items):
        v, fb = items[k]
        key = "<a key built at runtime>" if k == "?" else k
        here = f"{path}.{key}" if path else key
        if isinstance(v, dict) and "formula" in v:
            off = int(v["offset"], 16)
            field = FIELDS.get(off)
            if field is None or not isinstance(fb, (int, float)) or isinstance(fb, bool):
                unresolved.append(here)
                continue
            lines.append(f"{pad}({rs_str(k)}, Formula {{ row: {v['formula']}, field: Field::{field}, default: {float(fb)!r} }}),")
        elif isinstance(v, dict) and set(v) & {"unknown", "str", "fn", "tab"}:
            unresolved.append(here)
        elif isinstance(v, dict):
            inner = consts(v, fb if isinstance(fb, dict) else {}, here, unresolved, indent + 4)
            lines.append(f"{pad}({rs_str(k)}, Table(&[")
            lines.extend(inner)
            lines.append(f"{pad}])),")
        elif isinstance(v, bool):
            unresolved.append(here)
        else:
            lines.append(f"{pad}({rs_str(k)}, {num(v)}),")
    return lines


def main():
    exe = sys.argv[1]
    out = sys.argv[2] if len(sys.argv) > 2 else OUT
    ops = openers()
    found = run_luaregs(exe, ops, False)
    missing = run_luaregs(exe, ops, True)
    libs = {}
    for addr, name, flags in ops:
        entry = found[name]
        regs = entry["libs"]
        if name in regs:
            picked = [name]
        else:
            picked = list(regs)
        for lib in picked:
            if lib in libs:
                continue
            fb = missing[name]["libs"].get(lib, {}).get("constants", {})
            libs[lib] = (int(addr, 16), "eager" not in flags, regs[lib], fb)
    w = []
    w.append("// Generated by tools/lua_api/gen_lua_libs.py from the client's Lua library registration functions")
    w.append("// (tools/lua_api/lua_lib_openers.txt). Do not edit: rerun the script.")
    w.append("")
    w.append("use crate::catalog::Const::{IMPORTS};")
    w.append("use crate::catalog::{Field, LibDef};")
    w.append("")
    w.append("pub static LIBS: &[LibDef] = &[")
    for lib in sorted(libs):
        addr, preload, reg, fb = libs[lib]
        unresolved = []
        body = consts(reg["constants"], fb, "", unresolved, 12)
        w.append("    LibDef {")
        w.append(f"        name: {rs_str(lib)},")
        w.append(f"        opener: {addr:#x},")
        w.append(f"        preload: {'true' if preload else 'false'},")
        if body:
            w.append("        constants: &[")
            w.extend(body)
            w.append("        ],")
        else:
            w.append("        constants: &[],")
        fns = ", ".join(f"({rs_str(n)}, {a})" for n, a in reg["functions"])
        w.append(f"        functions: &[{fns}],")
        w.append(f"        unresolved: &[{', '.join(rs_str(u) for u in unresolved)}],")
        w.append("    },")
    w.append("];")
    pe = PE(exe)
    for rust, addr, count, who in GLOBAL_TABLES:
        w.append("")
        w.append(f"/// The {count} {{name, function}} entries at `{addr:#x}` ({who}).")
        w.append(f"pub static {rust}: &[(&str, u64)] = &[")
        for i in range(count):
            name = pe.cstr(pe.u64(addr + 16 * i))
            fn = pe.u64(addr + 16 * i + 8)
            assert name and pe.is_exec(fn), (rust, i, name, hex(fn))
            w.append(f"    ({rs_str(name)}, {fn:#x}),")
        w.append("];")
    w.append("")
    w.append("/// The methods of the game's object classes, by class, without the metamethods.")
    w.append("pub static OBJECT_CLASSES: &[(&str, &[(&str, u64)])] = &[")
    for cls, rows in class_methods(pe).items():
        w.append(f"    ({rs_str(cls)}, &[")
        w.extend(f"        ({rs_str(n)}, {fn:#x})," for n, fn in rows)
        w.append("    ]),")
    w.append("];")
    w.append("")
    text = "\n".join(w)
    used = [v for v in ("Formula", "Int", "Num", "Table") if f"{v}(" in text or f"{v} {{" in text]
    text = text.replace("{IMPORTS}", "{" + ", ".join(used) + "}", 1)
    os.makedirs(os.path.dirname(out), exist_ok=True)
    with open(out, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print(f"{len(libs)} libraries -> {out}")


if __name__ == "__main__":
    main()
