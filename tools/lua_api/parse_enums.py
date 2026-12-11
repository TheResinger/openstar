"""Recover enum/constant tables from Ghidra pseudocode of WildStar's Lua
library registration functions.

Usage:
    python -I tools/lua_api/parse_enums.py <dir of <addr>.c pseudocode> <WildStar64.exe> <envs.json> <out.json>

<addr>.c files hold Ghidra pseudocode, named by function entry address.
<envs.json> comes from scan_lua_envs.py: its enum_set (FUN_1400eff50) call
arguments are read from machine code because Ghidra drops them from the
pseudocode, and are consumed in address order as the text reaches each call.
Short string literals Ghidra left as DAT_xxx are read from the exe.

The pseudocode is produced by decompiling the functions that call
luaL_register / luaL_newmetatable (see scan_lua_envs.py). Lua 5.1 API calls
are inlined by the compiler, so the enums appear as raw stack writes. The
helpers recognised here (addresses in WildStar64.exe):

  FUN_140058710(L, "s", len)   lua_pushlstring
  FUN_14005c1b0(L, 0, 0)       luaH_new (lua_createtable body)
  FUN_140062650(L, "s", len)   luaS_newlstr (lua_setfield/getfield key)
  FUN_140057020(L, "lib", reg) luaL_register
  FUN_1400569b0(L, "tname")    luaL_newmetatable
  *p = <bits>; *(p+1) = 3      lua_pushnumber (tag 3 = LUA_TNUMBER)

Two shapes are decoded:
  A) pushlstring(Name) createtable { pushlstring(Key) pushnumber(V) settable }*
     -> lib.Name = { Key = V, ... }
  B) pushnumber(V) setfield(-2, "Key") -> lib.Key = V
Entries filled by out-of-line helpers (FUN_1400f06f0, FUN_1400eff50, ...)
cannot be decoded from text and are counted as `opaque`.
"""

import json
import os
import re
import struct
import sys

RE_PUSHSTR = re.compile(r'FUN_140058710\([^,]+,"([^"]*)"')
RE_PUSHDAT = re.compile(r'FUN_140058710\([^,]+,&?DAT_([0-9a-f]+)')
RE_ENUMSET = re.compile(r'FUN_1400eff50\(')
RE_ENUMTABLE = re.compile(r'FUN_1400f0490\(')
RE_NEWTABLE = re.compile(r'FUN_14005c1b0\(')
RE_NEWSTR = re.compile(r'FUN_140062650\([^,]+,"([^"]*)"')
RE_REGISTER = re.compile(r'FUN_140057020\([^,]+,"([^"]*)"')
RE_REGISTER_DAT = re.compile(r'FUN_140057020\([^,]+,&?(DAT_[0-9a-f]+)')
RE_NEWMT = re.compile(r'FUN_1400569b0\([^,]+,"([^"]*)"')
RE_NUMSTORE = re.compile(r'^\s*\*(\w+) = (0x[0-9a-f]+|\d+);\s*$')
RE_TAG3 = re.compile(r'^\s*\*\(undefined4 \*\)\((\w+) \+ 1\) = 3;\s*$')
RE_CLOSE = re.compile(r'FUN_14005ea50\([^,]+,\w+ \+ -0x30,')
RE_HELPER = re.compile(r'(FUN_1400f06f0)\(')
RE_CREATETABLE_FN = re.compile(r'FUN_140058900\(')


def bits_to_num(tok):
    v = int(tok, 16) if tok.startswith("0x") else int(tok)
    if v == 0:
        return 0
    d = struct.unpack("<d", struct.pack("<Q", v & 0xFFFFFFFFFFFFFFFF))[0]
    return int(d) if d == int(d) else d


def decode_desc(pe, va, count):
    """{const wchar_t *name; int value; pad} x count (16-byte stride)."""
    out = {}
    for i in range(count):
        name = pe.wstr(pe.u64(va + 16 * i) or 0)
        raw = pe.read(va + 16 * i + 8, 4)
        if name is None or raw is None:
            break
        out[name] = struct.unpack("<i", raw)[0]
    return out


def parse(text, fname, pe=None, enum_calls=None, table_calls=None):
    enum_calls = list(enum_calls or [])
    table_calls = list(table_calls or [])
    lines = text.splitlines()
    owner = None
    results = []
    cur = None          # current enum table being filled (shape A)
    pending_key = None  # key pushed, waiting for value
    pending_num = None  # number pushed, waiting for setfield key (shape B)
    last_num_var = None
    last_num_val = None
    pending_name = None
    for i, ln in enumerate(lines):
        m = RE_REGISTER.search(ln)
        if m:
            owner = m.group(1)
            continue
        m = RE_REGISTER_DAT.search(ln)
        if m and not RE_REGISTER.search(ln):
            owner = owner or m.group(1)
        m = RE_NEWMT.search(ln)
        if m:
            owner = m.group(1)
            continue
        m = RE_PUSHSTR.search(ln)
        md = RE_PUSHDAT.search(ln) if not m else None
        if m or (md and pe is not None and pe.cstr(int(md.group(1), 16))):
            s = m.group(1) if m else pe.cstr(int(md.group(1), 16))
            if cur is not None and pending_name is None:
                pending_key = s
            pending_name = s
            continue
        if RE_NEWTABLE.search(ln) and pending_name is not None:
            cur = {"owner": owner, "name": pending_name, "entries": {}, "opaque": 0, "file": fname}
            results.append(cur)
            pending_name = None
            pending_key = None
            continue
        m = RE_NUMSTORE.match(ln)
        if m:
            last_num_var, last_num_val = m.group(1), m.group(2)
            continue
        m = RE_TAG3.match(ln)
        if m and last_num_var == m.group(1):
            val = bits_to_num(last_num_val)
            if cur is not None and pending_name is not None:
                cur["entries"][pending_name] = val
                pending_name = None
            else:
                pending_num = val
            continue
        if RE_CREATETABLE_FN.search(ln) and pending_name is not None:
            cur = {"owner": owner, "name": pending_name, "entries": {}, "opaque": 0, "file": fname}
            results.append(cur)
            pending_name = None
            continue
        if RE_ENUMTABLE.search(ln):
            c = table_calls.pop(0) if table_calls else None
            a = c["args"] if c else {}
            if isinstance(a.get("r8"), str) and isinstance(a.get("r9"), str) and a["r9"].startswith("0x") \
                    and isinstance(a.get("arg5"), int):
                results.append({"owner": owner, "name": a["r8"], "opaque": 0, "file": fname,
                                "source": "reflection FUN_1400f0490 desc %s" % a["r9"],
                                "entries": decode_desc(pe, int(a["r9"], 16), a["arg5"])})
            else:
                results.append({"owner": owner, "name": a.get("r8") if isinstance(a.get("r8"), str) else "?",
                                "opaque": 1, "file": fname, "entries": {}})
            continue
        if RE_ENUMSET.search(ln):
            c = enum_calls.pop(0) if enum_calls else None
            if cur is not None and c and isinstance(c["args"].get("r8"), str) and "r9" in c["args"]:
                cur["entries"][c["args"]["r8"]] = c["args"]["r9"]
            elif cur is not None:
                cur["opaque"] += 1
            continue
        if RE_HELPER.search(ln) and cur is not None:
            cur["opaque"] += 1
            continue
        m = RE_NEWSTR.search(ln)
        if m and pending_num is not None:
            results.append({"owner": owner, "name": None, "field": m.group(1), "value": pending_num, "file": fname})
            pending_num = None
            continue
        if RE_CLOSE.search(ln) and cur is not None:
            cur = None
            pending_name = None
            continue
    return results


def main():
    src, exe, envs_path, out = sys.argv[1:5]
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    from pe import PE
    pe = PE(exe)
    envs = json.load(open(envs_path, encoding="utf-8"))
    sets = sorted((int(c["site"], 16), c) for calls in envs.values() for c in calls
                  if c["helper"] == "enum_set")
    tabs = sorted((int(c["site"], 16), c) for calls in envs.values() for c in calls
                  if c["helper"] == "enum_table")
    files = sorted(int(fn[:-2], 16) for fn in os.listdir(src) if fn.endswith(".c"))
    allres = []
    for k, entry in enumerate(files):
        end = files[k + 1] if k + 1 < len(files) else 1 << 64
        mine = [c for site, c in sets if entry <= site < end]
        mtabs = [c for site, c in tabs if entry <= site < end]
        with open(os.path.join(src, "%x.c" % entry), encoding="utf-8") as f:
            allres += parse(f.read(), "%x" % entry, pe, mine, mtabs)
    enums = [r for r in allres if r.get("name")]
    fields = [r for r in allres if not r.get("name")]
    with open(out, "w", encoding="utf-8") as f:
        json.dump({"enums": enums, "fields": fields}, f, indent=1)
    print("enum tables=%d entries=%d loose fields=%d" % (
        len(enums), sum(len(e["entries"]) for e in enums), len(fields)))


if __name__ == "__main__":
    main()
