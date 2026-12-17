"""Map which Lua libraries/globals each WildStar UI environment registers.

Usage:
    python -I tools/lua_api/scan_lua_envs.py <WildStar64.exe> <regs.json> <out.json>

<regs.json> is the output of scan_lua_regs.py (used to name tables).

Finds every direct call to the registration helpers identified in
docs/LUA_API.md and recovers their constant arguments from the RIP-relative LEAs
and `mov r8d, imm32` that precede the call (best effort, linear byte scan; an
argument passed through a register copy shows as null). Tail calls (`jmp`)
from small thunks count too: many events are fired that way. Calls are
grouped by the containing function according to .pdata.
"""

import json
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pe import PE, load_pdata, containing  # noqa: E402

# Helper functions in WildStar64.exe (evidence in docs/LUA_API.md).
HELPERS = {
    0x140057020: "luaL_register",          # (L, libname, luaL_Reg*)
    0x1400569B0: "luaL_newmetatable",      # (L, tname)
    0x1400E9C20: "ui_register_globals",    # (CUIMgr*, luaL_Reg*, count)
    0x1400F2440: "lua_preload",            # (CLuaState*, name, lua_CFunction) -> package.preload[name]
    0x1400F2390: "lua_register_callback",  # (CLuaState*, name, native)
    0x1401395D0: "addon_add",              # (AddonMgr*, folder, name, ...) PROVISIONAL
    0x1400E7190: "ui_add_stratum",         # (CUIMgr*, L"name", flag) PROVISIONAL
    0x1400EFF50: "enum_set",               # (L, _, const char *key, int value): t[key] = value
    0x1400F06F0: "enum_set_res",           # (L, _, key via FUN_14018f0e0, int value)
    0x1400EA3E0: "fire_event",             # (CUIMgr*, const char *event, const char *fmt, ...) -> bool handled
    0x1400EA400: "fire_event_v",           # (CUIMgr*, const char *event, const char *fmt, va_list)
    0x1400F0490: "enum_table",             # (L, _, const char *name, {wchar_t*, int}[] desc, uint count)
}
REG = ["rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi",
       "r8", "r9", "r10", "r11", "r12", "r13", "r14", "r15"]


def main():
    exe, regs_path, out_path = sys.argv[1:4]
    p = PE(exe)
    regs = json.load(open(regs_path, encoding="utf-8"))["tables"]
    table_by_addr = {int(t["address"], 16): t for t in regs}
    pdata = load_pdata(p)
    starts = [x[0] for x in pdata]

    s = p.section(".text")
    base = s["va"]
    d = p.data[s["raw"]:s["raw"] + s["rawsize"]]
    calls = []
    for i in range(len(d) - 5):
        if d[i] in (0xE8, 0xE9):  # call, or jmp (tail call from small thunks)
            tgt = base + i + 5 + struct.unpack_from("<i", d, i + 1)[0]
            if tgt in HELPERS:
                calls.append((base + i, tgt))

    WIDE = {"enum_set_res", "ui_add_stratum", "addon_add"}

    def describe(va, wide=False):
        if va in table_by_addr:
            t = table_by_addr[va]
            return {"table": "0x%x" % va, "entries": len(t["entries"]),
                    "first": t["entries"][0]["name"]}
        if wide:
            w = p.wstr(va, 256)
            if w:
                return "L\"%s\"" % w
        sname = p.cstr(va, 128)
        if sname:
            return sname
        b = p.read(va, 1)
        if b == b"\0":
            return ""
        if p.is_exec(va):
            return {"func": "0x%x" % va}
        return "0x%x" % va

    results = {}
    for site, tgt in calls:
        off = site - base
        args = {}
        # scan back up to 80 bytes for arg-setting instructions
        for back in range(1, 80):
            j = off - back
            if j < 0:
                break
            b0 = d[j]
            if b0 in (0xE8, 0xE9) and back >= 5 and (base + j + 5 + struct.unpack_from("<i", d, j + 1)[0]) in HELPERS:
                break  # previous helper call: its args are not ours
            if b0 in (0x48, 0x4C) and d[j + 1] == 0x8D and (d[j + 2] & 0xC7) == 0x05 and back >= 7:
                reg = REG[((d[j + 2] >> 3) & 7) + (8 if b0 == 0x4C else 0)]
                if reg in ("rdx", "r8", "r9") and reg not in args:
                    va = base + j + 7 + struct.unpack_from("<i", d, j + 3)[0]
                    args[reg] = describe(va, HELPERS[tgt] in WIDE)
            elif b0 == 0x41 and d[j + 1] == 0xB8 and back >= 6:   # mov r8d, imm32
                if "r8" not in args:
                    args["r8"] = struct.unpack_from("<i", d, j + 2)[0]
            elif b0 == 0x41 and d[j + 1] == 0xB9 and back >= 6:   # mov r9d, imm32
                if "r9" not in args:
                    args["r9"] = struct.unpack_from("<i", d, j + 2)[0]
            elif b0 == 0x45 and d[j + 1] == 0x33 and d[j + 2] == 0xC9 and back >= 3:  # xor r9d, r9d
                if "r9" not in args:
                    args["r9"] = 0
            elif b0 == 0xC7 and d[j + 1] == 0x44 and d[j + 2] == 0x24 and d[j + 3] == 0x20 and back >= 8:
                if "arg5" not in args:                             # mov dword [rsp+20h], imm32
                    args["arg5"] = struct.unpack_from("<i", d, j + 4)[0]
            elif b0 == 0xBA and back >= 5:                         # mov edx, imm32
                if "rdx" not in args:
                    args["rdx"] = struct.unpack_from("<i", d, j + 1)[0]
        fn = containing(starts, pdata, site)
        key = "0x%x" % fn if fn else "nopdata:0x%x" % site  # e.g. tail-call thunks
        results.setdefault(key, []).append({"site": "0x%x" % site, "helper": HELPERS[tgt], "args": args})

    with open(out_path, "w", encoding="utf-8") as f:
        json.dump(results, f, indent=1)
    print("calls=%d functions=%d" % (len(calls), len(results)))


if __name__ == "__main__":
    main()
