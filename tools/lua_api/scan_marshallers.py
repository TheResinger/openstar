"""Recover the event-argument type codes used by WildStar's C++ -> Lua calls.

Usage:
    python -I tools/lua_api/scan_marshallers.py <WildStar64.exe> <out.json>

Events are fired with a printf-like format string, e.g.
FUN_1400ea3e0(uiMgr, "LoginError", "S>b", ...): one character per argument,
'>' separates arguments from expected return values. Each character is served
by a marshaller object registered with FUN_1400f1b30; its vtable is
  [0] char code()  -> compiled as `mov al, imm8; ret` (B0 xx C3)
  [1] push(lua_State*, va_list*)
  [2] pop(lua_State*, int idx, va_list*)
This script finds every such vtable in .rdata and lists the C strings that
the push/pop functions reference (metatable names such as "Game.Unit"
identify userdata types). Type names are a hint, confirm by decompiling.
"""
import json, os, struct, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pe import PE, load_pdata  # noqa: E402

def strings_in(p, pd_map, fn):
    end = pd_map.get(fn)
    if not end:
        return []
    d = p.read(fn, end - fn) or b""
    out = []
    for i in range(len(d) - 7):
        if d[i] in (0x48, 0x4C) and d[i + 1] == 0x8D and (d[i + 2] & 0xC7) == 5:
            t = fn + i + 7 + struct.unpack_from("<i", d, i + 3)[0]
            s = p.cstr(t, 96)
            if s and len(s) > 2:
                out.append(s)
    return out

def main():
    p = PE(sys.argv[1])
    pd = load_pdata(p)
    pd_map = {b: e for b, e in pd}
    s = p.section(".rdata")
    res = []
    for off in range(0, s["rawsize"] - 24, 8):
        va = s["va"] + off
        f0, f1, f2 = (p.u64(va + 8 * k) for k in range(3))
        if not (f0 and p.is_exec(f0) and f1 and p.is_exec(f1) and f2 and p.is_exec(f2)):
            continue
        b = p.read(f0, 3)
        if b and b[0] == 0xB0 and b[2] == 0xC3 and 0x20 < b[1] < 0x7F:
            res.append({"code": chr(b[1]), "vtable": "0x%x" % va, "push": "0x%x" % f1, "pop": "0x%x" % f2,
                        "push_strings": strings_in(p, pd_map, f1), "pop_strings": strings_in(p, pd_map, f2)})
    with open(sys.argv[2], "w", encoding="utf-8") as f:
        json.dump(res, f, indent=1)
    for r in res:
        print(r["code"], r["vtable"], r["push"], r["pop"], r["push_strings"][:4], r["pop_strings"][:4])

if __name__ == "__main__":
    main()
