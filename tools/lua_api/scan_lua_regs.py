"""Extract the Lua C API registration tables from WildStar64.exe.

Usage:
    python -I tools/lua_api/scan_lua_regs.py <WildStar64.exe> <out.json> [out.md]

What it does (static, no execution):
  1. Scans .rdata/.data for luaL_Reg arrays: consecutive 16-byte
     {const char *name, lua_CFunction func} pairs whose name is a printable
     C string and whose func points into an executable section. A run of >= 2
     such pairs is a candidate run. Runs are split wherever code loads the
     address of an entry (count-based arrays are not {0,0}-terminated), and
     single-entry runs are kept only when code references them.
  2. Indexes every RIP-relative LEA in .text and, for each table, finds the
     code that loads the table address. Around each load site it records:
       * the nearest preceding LEA of a printable C string (usually the
         library/metatable name passed to luaL_register / luaL_newmetatable),
       * the first direct CALL after the load (the registration helper).
  3. Writes a JSON catalogue and, optionally, a Markdown rendering.

The binary is proprietary; run this against your own copy and keep the output
out of the repository if it contains anything beyond names and addresses.
"""

import json
import os
import struct
import sys
from collections import defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pe import PE  # noqa: E402


def find_tables(p):
    tables = []
    for sname in (".rdata", ".data"):
        s = p.section(sname)
        base = s["va"]
        d = p.data[s["raw"]:s["raw"] + s["rawsize"]]
        i, n = 0, len(d)
        while i + 16 <= n:
            entries = []
            j = i
            while j + 16 <= n:
                a, b = struct.unpack_from("<QQ", d, j)
                nm = p.cstr(a) if a else None
                if nm and b and p.is_exec(b):
                    entries.append({"name": nm, "func": "0x%x" % b, "name_addr": "0x%x" % a})
                    j += 16
                else:
                    break
            if len(entries) >= 1:
                term = d[j:j + 16] == b"\0" * 16
                tables.append({"address": "0x%x" % (base + i), "section": sname,
                               "terminated": term, "entries": entries})
                i = j
            else:
                i += 8
    return tables


def split_tables(tables, by_target):
    """Split runs at every entry address that code references.

    Arrays registered with an explicit count (ui_register_globals) are not
    {0,0}-terminated, so several of them can sit back to back and be detected
    as one run. A run is cut wherever .text loads the address of an entry.
    Single-entry runs are kept only when code references them.
    """
    out = []
    for t in tables:
        start = int(t["address"], 16)
        cur = {"address": t["address"], "section": t["section"], "terminated": False, "entries": []}
        for idx, e in enumerate(t["entries"]):
            va = start + 16 * idx
            if idx > 0 and va in by_target:
                out.append(cur)
                cur = {"address": "0x%x" % va, "section": t["section"], "terminated": False, "entries": []}
            cur["entries"].append(e)
        cur["terminated"] = t["terminated"]
        out.append(cur)
    return [t for t in out if len(t["entries"]) >= 2 or int(t["address"], 16) in by_target]


def index_text(p):
    """Return (lea_by_target, lea_sites_sorted, calls) for .text.

    lea_by_target: target VA -> [site VA]
    leas: list of (site VA, target VA, reg) sorted by site
    calls: dict site VA -> call target (E8 rel32)
    This is a linear byte scan, not a disassembly, so it can report
    false positives inside other instructions; callers filter by target.
    """
    s = p.section(".text")
    base = s["va"]
    d = p.data[s["raw"]:s["raw"] + s["rawsize"]]
    by_target = defaultdict(list)
    leas = []
    calls = {}
    n = len(d)
    for i in range(n - 7):
        b0 = d[i]
        if b0 in (0x48, 0x4C) and d[i + 1] == 0x8D and (d[i + 2] & 0xC7) == 0x05:
            disp = struct.unpack_from("<i", d, i + 3)[0]
            site = base + i
            tgt = site + 7 + disp
            reg = ((d[i + 2] >> 3) & 7) + (8 if b0 == 0x4C else 0)
            by_target[tgt].append(site)
            leas.append((site, tgt, reg))
        elif b0 == 0xE8:
            disp = struct.unpack_from("<i", d, i + 1)[0]
            calls[base + i] = base + i + 5 + disp
    leas.sort()
    return by_target, leas, calls


REG = ["rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi",
       "r8", "r9", "r10", "r11", "r12", "r13", "r14", "r15"]


# Lua 5.1 API functions identified in WildStar64.exe (see docs/LUA_API.md for evidence).
LUAL_NEWMETATABLE = 0x1400569B0
LUAL_REGISTER = 0x140057020


def anchors(p, leas, calls, target):
    """Call sites of `target` with the C string last LEA'd into rdx before it."""
    import bisect
    sites_only = [x[0] for x in leas]
    out = []
    for site, tgt in calls.items():
        if tgt != target:
            continue
        k = bisect.bisect_left(sites_only, site) - 1
        name = None
        while k >= 0 and site - leas[k][0] <= 48:
            if REG[leas[k][2]] == "rdx":
                name = p.cstr(leas[k][1], 128)
                break
            k -= 1
        out.append((site, name))
    out.sort()
    return out


def annotate(p, tables, by_target, leas, calls):
    import bisect
    sites_only = [x[0] for x in leas]
    mt = anchors(p, leas, calls, LUAL_NEWMETATABLE)
    mt_sites = [x[0] for x in mt]
    for t in tables:
        tva = int(t["address"], 16)
        refs = []
        for site in by_target.get(tva, []):
            k = bisect.bisect_left(sites_only, site)
            # preceding string LEAs within 64 bytes
            names = []
            kk = k - 1
            while kk >= 0 and site - leas[kk][0] <= 64:
                sstr = p.cstr(leas[kk][1], 128)
                if sstr:
                    names.append({"site": "0x%x" % leas[kk][0], "reg": REG[leas[kk][2]], "string": sstr})
                kk -= 1
            # following string LEAs within 24 bytes (arg order may be swapped)
            after = []
            kk = k + 1
            while kk < len(leas) and leas[kk][0] - site <= 24:
                sstr = p.cstr(leas[kk][1], 128)
                if sstr:
                    after.append({"site": "0x%x" % leas[kk][0], "reg": REG[leas[kk][2]], "string": sstr})
                kk += 1
            call = None
            for off in range(7, 48):
                if site + off in calls:
                    call = "0x%x" % calls[site + off]
                    break
            reg = REG[[x for x in leas if x[0] == site][0][2]] if False else None
            k2 = bisect.bisect_left(mt_sites, site) - 1
            metatable = None
            if k2 >= 0 and site - mt[k2][0] <= 1024:
                metatable = mt[k2][1]
            # Window classes copy the base + subclass arrays to the stack first
            # and call luaL_newmetatable afterwards.
            if k2 + 1 < len(mt) and 0 < mt[k2 + 1][0] - site <= 400:
                metatable = mt[k2 + 1][1] or metatable
            refs.append({"site": "0x%x" % site, "metatable": metatable, "strings_before": names,
                         "strings_after": after, "next_call": call})
        t["code_refs"] = refs
        # best-guess library name: string loaded into rdx (arg2) just before
        guess = None
        kind = "unreferenced" if not refs else "other"
        for r in refs:
            if r["next_call"] == "0x%x" % LUAL_REGISTER:
                kind = "luaL_register"
        if kind != "luaL_register":
            for r in refs:
                if r["metatable"]:
                    kind = "metatable-methods"
                    guess = r["metatable"]
                    break
        t["kind"] = kind
        for r in refs if guess is None else []:
            for nm in r["strings_before"] + r["strings_after"]:
                if nm["reg"] == "rdx":
                    guess = nm["string"]
                    break
            if guess:
                break
        t["name_guess"] = guess
    return tables


def write_md(tables, path):
    out = ["# WildStar64.exe Lua registration tables (machine-generated)",
           "",
           "Generated by `tools/lua_api/scan_lua_regs.py`. One section per luaL_Reg",
           "array found in the binary. `name_guess` is the C string loaded into `rdx`",
           "next to the table's load site (the luaL_register / metatable name); a",
           "missing or wrong guess is possible and is resolved by hand in docs/LUA_API.md.",
           ""]
    for t in tables:
        refs = ", ".join(r["site"] for r in t["code_refs"]) or "none found"
        calls = ", ".join(sorted({r["next_call"] for r in t["code_refs"] if r["next_call"]}))
        out.append("## %s (table %s, %d entries, %s)" % (t["name_guess"] or "?", t["address"], len(t["entries"]), t["kind"]))
        out.append("")
        out.append("Loaded at: %s; next call: %s" % (refs, calls or "?"))
        out.append("")
        out.append("| Name | Native |")
        out.append("|------|--------|")
        for e in t["entries"]:
            out.append("| `%s` | `%s` |" % (e["name"], e["func"]))
        out.append("")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(out))


def main():
    exe, out_json = sys.argv[1], sys.argv[2]
    p = PE(exe)
    tables = find_tables(p)
    by_target, leas, calls = index_text(p)
    tables = split_tables(tables, by_target)
    annotate(p, tables, by_target, leas, calls)
    with open(out_json, "w", encoding="utf-8") as f:
        json.dump({"image_base": "0x%x" % p.image_base, "tables": tables}, f, indent=1)
    if len(sys.argv) > 3:
        write_md(tables, sys.argv[3])
    print("tables=%d functions=%d" % (len(tables), sum(len(t["entries"]) for t in tables)))


if __name__ == "__main__":
    main()
