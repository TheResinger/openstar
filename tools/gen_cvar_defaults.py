"""Generate crates/lua/src/generated/cvar_defaults.rs: the client's console variables and their defaults.

    python tools/gen_cvar_defaults.py Client64/WildStar64.exe crates/lua/src/generated/cvar_defaults.rs

Needs `pip install capstone pefile`. Each console variable is a static object whose dynamic initializer registers it
with FUN_14019d520(DAT_140c63750 + 8, obj + 8) (the name pointer at obj+8), stores its vtable at obj+0 and fills its
fields with RIP-relative stores. The initializers are found from the calls to FUN_14019d520, bounded by the exception
table (.pdata), and emulated in address order over one memory overlay, since some copy their defaults from globals an
earlier initializer filled (lod.viewDistance from the lod defaults). The vtable's second entry returns the type
(0 bool, 1 int, 3 uint, 5 float, 7, 8, 9 vector, 0xc colour); `Apollo.ResetConsoleVariable` (FUN_14011ee70)
restores the default from +0x27 (bool) or +0x3c (number), which is what this emits. Types 7, 8, 9 and 0xc are left
out (built by hand in crates/lua/src/cvars.rs where needed).

It also emits the two fields the object's static data holds before its initializer runs: the home settings layer at
+0x10 (0 Machine, 1 User, 2 Account, 3 Realm, 4 Character; reads and writes use `min(home, current layer)`,
FUN_14011eb60 / FUN_14011e290) and the flags at +0x14, whose bit 0 keeps the variable out of the settings files
(FUN_14019cc10). With the clamp flag at +0x48 set, a number keeps to the range at +0x34 (min) and +0x38 (max), typed
as the value (FUN_14001a820 calls vtable +0x30, FUN_14019c150 for a float); that range is emitted too.
"""
import json
import struct
import sys

import capstone
import pefile
from capstone import x86

EXE = sys.argv[1]
OUT = sys.argv[2]
REGISTER = 0x14019D520

pe = pefile.PE(EXE, fast_load=True)
pe.parse_data_directories(directories=[pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_EXCEPTION"]])
base = pe.OPTIONAL_HEADER.ImageBase
image = pe.get_memory_mapped_image()


def read(va, n):
    off = va - base
    return image[off:off + n]


def cstr(va, wide):
    out = bytearray()
    step = 2 if wide else 1
    while True:
        b = read(va, step)
        if not b or b == b"\0" * step:
            break
        out += b
        va += step
        if len(out) > 1000:
            break
    return out.decode("utf-16-le" if wide else "latin-1", "replace")


text = next(s for s in pe.sections if s.Name.rstrip(b"\0") == b".text")
tva = base + text.VirtualAddress
tbytes = read(tva, text.Misc_VirtualSize)

md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_64)
md.detail = True

# Call sites of the registration function.
sites = []
i = 0
while True:
    i = tbytes.find(b"\xe8", i)
    if i < 0 or i + 5 > len(tbytes):
        break
    rel = struct.unpack_from("<i", tbytes, i + 1)[0]
    if tva + i + 5 + rel == REGISTER:
        sites.append(tva + i)
    i += 1


FUNCS = sorted((base + e.struct.BeginAddress, base + e.struct.EndAddress) for e in pe.DIRECTORY_ENTRY_EXCEPTION)
import bisect
STARTS = [f[0] for f in FUNCS]


def func_start(va):
    """The function containing `va`, from the exception table (.pdata)."""
    i = bisect.bisect_right(STARTS, va) - 1
    if i >= 0 and FUNCS[i][0] <= va < FUNCS[i][1]:
        return FUNCS[i]
    return None


def mem_target(insn, op):
    if op.mem.base == x86.X86_REG_RIP and op.mem.index == 0:
        return insn.address + insn.size + op.mem.disp
    return None


results = {}
funcs = sorted({f for f in (func_start(s) for s in sites) if f})
print(len(funcs), "initializer functions")
writes = {}  # va -> byte, shared: initializers run in address order
def mread(t, n):
    return bytes(writes.get(t + k, read(t + k, 1)[0]) for k in range(n))
for start, end in funcs:
    code = read(start, end - start)
    regs = {}  # reg name -> int value (GPR) or bytes (xmm)
    objs = []  # registered object addresses (obj = rdx - 8)
    for insn in md.disasm(code, start):
        m = insn.mnemonic
        ops = insn.operands
        if m in ("ret", "int3"):
            break
        if m == "jmp" and insn.address + insn.size >= end:
            break
        if m == "call":
            if ops and ops[0].type == x86.X86_OP_IMM and ops[0].imm == REGISTER and "rdx" in regs:
                objs.append(regs["rdx"] - 8)
            regs.pop("rax", None)
            regs.pop("rcx", None)
            regs.pop("rdx", None)
            regs.pop("r8", None)
            regs.pop("r9", None)
            continue
        if len(ops) == 2:
            d, s = ops
            dname = insn.reg_name(d.reg) if d.type == x86.X86_OP_REG else None
            if m == "lea" and dname:
                t = mem_target(insn, s)
                if t is not None:
                    regs[dname] = t
                    continue
            if m == "xor" and dname and s.type == x86.X86_OP_REG and d.reg == s.reg:
                regs[dname] = 0
                if dname.startswith("e"):
                    regs["r" + dname[1:]] = 0
                if dname.startswith("xmm"):
                    regs[dname] = b"\0" * 16
                continue
            if m in ("xorps", "pxor") and dname and s.type == x86.X86_OP_REG and d.reg == s.reg:
                regs[dname] = b"\0" * 16
                continue
            if m == "mov" and dname and s.type == x86.X86_OP_IMM:
                regs[dname] = s.imm & ((1 << (8 * d.size)) - 1)
                if dname.startswith("e"):
                    regs["r" + dname[1:]] = regs[dname]
                continue
            if m == "mov" and dname and s.type == x86.X86_OP_MEM:
                t = mem_target(insn, s)
                if t is not None and not (0x140C63750 <= t < 0x140C63758):
                    regs[dname] = int.from_bytes(mread(t, d.size), "little")
                else:
                    regs.pop(dname, None)
                continue
            if m in ("movdqa", "movaps", "movups", "movdqu") and dname and s.type == x86.X86_OP_MEM:
                t = mem_target(insn, s)
                if t is not None:
                    regs[dname] = mread(t, 16)
                continue
            if m in ("movss", "movd") and dname and s.type == x86.X86_OP_MEM:
                t = mem_target(insn, s)
                if t is not None:
                    regs[dname] = mread(t, 4) + b"\0" * 12
                continue
            if m == "movsd" and dname and s.type == x86.X86_OP_MEM:
                t = mem_target(insn, s)
                if t is not None:
                    regs[dname] = mread(t, 8) + b"\0" * 8
                continue
            if m in ("movd", "movq") and dname and dname.startswith("xmm") and s.type == x86.X86_OP_REG:
                v = regs.get(insn.reg_name(s.reg))
                if isinstance(v, int):
                    regs[dname] = v.to_bytes(8, "little") + b"\0" * 8
                continue
            if d.type == x86.X86_OP_MEM:
                t = mem_target(insn, d)
                if t is None:
                    continue
                size = d.size
                if s.type == x86.X86_OP_IMM:
                    val = (s.imm & ((1 << (8 * size)) - 1)).to_bytes(size, "little")
                elif s.type == x86.X86_OP_REG:
                    v = regs.get(insn.reg_name(s.reg))
                    if v is None:
                        continue
                    if isinstance(v, int):
                        val = (v & ((1 << (8 * size)) - 1)).to_bytes(size, "little")
                    else:
                        val = v[:size]
                else:
                    continue
                for k, b in enumerate(val):
                    writes[t + k] = b
                continue
            if dname:
                regs.pop(dname, None)
    for obj in objs:
        name_ptr = int.from_bytes(read(obj + 8, 8), "little")
        # Static data before the initializer runs, overlaid with the writes.
        span = 0xC0
        raw = bytearray(read(obj, span))
        for k in range(span):
            if obj + k in writes:
                raw[k] = writes[obj + k]
        name = None
        for wide in (True, False):
            if base <= name_ptr < base + len(image):
                s = cstr(name_ptr, wide)
                if s and all(32 <= ord(c) < 127 for c in s) and len(s) > 2:
                    name = s
                    break
        results[hex(obj)] = {
            "name": name,
            "init": hex(start),
            "vtable": hex(int.from_bytes(raw[0:8], "little")),
            "bytes": raw.hex(),
        }

KINDS = {0: "Bool", 1: "Int", 3: "UInt", 5: "Float"}


def kind_of(vtable):
    f = int.from_bytes(read(vtable + 8, 8), "little")
    insn = next(md.disasm(read(f, 8), f))
    if insn.mnemonic == "xor":
        return 0
    if insn.mnemonic == "mov" and insn.operands[1].type == x86.X86_OP_IMM:
        return insn.operands[1].imm
    return None


rows = []
for obj, r in results.items():
    kind = KINDS.get(kind_of(int(r["vtable"], 16)))
    if kind is None or not r["name"]:
        continue
    b = bytes.fromhex(r["bytes"])
    if kind == "Bool":
        value = float(b[0x27] != 0)
    elif kind == "Int":
        value = float(struct.unpack_from("<i", b, 0x3C)[0])
    elif kind == "UInt":
        value = float(struct.unpack_from("<I", b, 0x3C)[0])
    else:
        value = struct.unpack_from("<f", b, 0x3C)[0]
    layer, flags = struct.unpack_from("<iI", b, 0x10)
    rng = None
    if kind != "Bool" and struct.unpack_from("<I", b, 0x48)[0] != 0:
        fmt = {"Int": "<i", "UInt": "<I", "Float": "<f"}[kind]
        rng = (float(struct.unpack_from(fmt, b, 0x34)[0]), float(struct.unpack_from(fmt, b, 0x38)[0]))
    rows.append((r["name"], kind, value, layer, flags, rng, int(r["init"], 16)))
rows.sort(key=lambda r: r[0].lower())

with open(OUT, "w", newline="\n") as f:
    f.write("// Generated by tools/gen_cvar_defaults.py from the console variables' static initializers in the client\n")
    f.write("// binary. Do not edit: rerun the script.\n\n")
    f.write("use crate::cvars::Kind::{self, Bool, Float, Int, UInt};\n\n")
    f.write("/// `(name, type, default, home layer, flags, range, initializer)`: the default `Apollo.ResetConsoleVariable`\n")
    f.write("/// restores, a float's as its `f32` value; the settings layer at `+0x10`, the flags at `+0x14`, and the\n")
    f.write("/// `(min, max)` a number is clamped to when its clamp flag (`+0x48`) is set.\n")
    f.write("pub const CVAR_DEFAULTS: &[(&str, Kind, f64, u8, u32, Option<(f64, f64)>, u64)] = &[\n")
    for name, kind, value, layer, flags, rng, init in rows:
        h = f"{init:x}"
        r = "None" if rng is None else f"Some(({rng[0]!r}, {rng[1]!r}))"
        f.write(f'    ("{name}", {kind}, {value!r}, {layer}, {flags}, {r}, 0x{h[:4]}_{h[4:]}),\n')
    f.write("];\n")
print(len(sites), "call sites,", len(results), "objects,", len(rows), "emitted")
