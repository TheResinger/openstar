#!/usr/bin/env python3
"""Generate openstar-wire codecs for the specs the imported codec lacks.

The codec in `crates/wire/src/generated/{messages,structs,arb,tests}.rs` was
generated from `spec/protocol` by a tool that is not part of this repository.
This script covers the specs written since: for every `spec/protocol/0x*.md`
whose opcode `messages.rs` does not define, it reads the spec's field table and,
when the layout is one it can express, writes

- `generated/ext_messages.rs`: the message structs, `Wire` and `Message` impls;
- `generated/ext_arb.rs`, `generated/ext_tests.rs`: round-trip tests;
- `generated/mod.rs`: the module list;

and regenerates the two files that list every message:

- `generated/any.rs`: `AnyMessage`, from the messages of `messages.rs` (in
  their order) followed by the extension messages;
- `generated/router.rs`: `ROUTES`, the imported routes plus one per extension
  message, sorted by opcode.

With no extension messages, `any.rs` and `router.rs` come out byte for byte as
imported (`--check` verifies that the files on disk are what this script
writes).

Layouts handled (v1): scalar fields (`bits`/`u8`/`u16`/`u32`/`u64` unsigned,
`s32`/`i32` signed, `bool`, `f32`), and a `u32`-style count followed by
`count x ...` rows of a scalar or of a struct `structs.rs` defines. S2C messages
are taken when `spec/INDEX-opcodes.tsv` lists an in-world handler (route: state
`World`, carrier `0x03DC`); C2S messages when the index lists an in-world sender
and the spec names the message's `0x038C` selector (route: state `World`, carrier
`0x038C`, that selector). Everything else is reported as skipped, with the reason.

Usage: python tools/gen_wire.py [--check] [--list-skipped]
"""

import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SPEC = os.path.join(ROOT, "spec", "protocol")
INDEX = os.path.join(ROOT, "spec", "INDEX-opcodes.tsv")
GEN = os.path.join(ROOT, "crates", "wire", "src", "generated")

HEADER = (
    "// @generated from the protocol specs in spec/ -- do not edit.\n"
    "// Provenance: the spec files and client functions cited on each item.\n"
)

RUST_KEYWORDS = {"type", "match", "fn", "struct", "enum", "mod", "use", "ref", "move", "self", "loop", "box", "impl", "trait", "where", "in", "as", "for", "if", "else", "let", "mut", "pub", "return", "static", "const", "crate", "super", "true", "false", "while", "break", "continue", "dyn", "async", "await", "unsafe", "extern", "override", "priv", "virtual", "yield", "final", "macro", "abstract", "become", "do", "typeof", "unsized", "try"}


class Skip(Exception):
    pass


def read(path):
    """The file's text with `\n` line ends (a Windows checkout may have `\r\n`)."""
    with open(path, encoding="utf-8", newline="") as f:
        return f.read().replace("\r\n", "\n")


def write(path, text, check, changed):
    old = read(path) if os.path.exists(path) else None
    if old == text:
        return
    changed.append(os.path.relpath(path, ROOT))
    if not check:
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)


# ---------------------------------------------------------------- inputs


def imported_messages():
    """(name, opcode) of every message `messages.rs` defines, in file order."""
    text = read(os.path.join(GEN, "messages.rs"))
    out = []
    for m in re.finditer(r"impl Message for (\w+) \{\n    const OPCODE: u16 = (0x[0-9A-F]{4});", text):
        out.append((m.group(1), int(m.group(2), 16)))
    return out


def struct_names():
    names = set()
    for f in ("structs.rs", "messages.rs"):
        names |= set(re.findall(r"^pub (?:struct|enum) (\w+)", read(os.path.join(GEN, f)), re.M))
    return names


def struct_min_bits_known(name):
    return f"<{name} as Wire>::MIN_BITS"


def index_rows():
    rows = {}
    lines = read(INDEX).splitlines()
    head = lines[0].split("\t")
    for line in lines[1:]:
        cols = line.split("\t")
        r = dict(zip(head, cols))
        rows[int(r["opcode_hex"], 16)] = r
    return rows


def front_matter(text):
    m = re.match(r"---\n(.*?)\n---\n", text, re.S)
    if not m:
        raise Skip("no front matter")
    fm = {}
    key = None
    for line in m.group(1).splitlines():
        if re.match(r"^\w[\w_]*:", line):
            key, _, v = line.partition(":")
            fm[key.strip()] = v.strip()
        elif key and line.startswith("  "):
            sub, _, v = line.strip().partition(":")
            fm.setdefault(key + "." + sub.strip(), v.strip())
    return fm


def field_rows(text):
    m = re.search(r"^## Fields in wire order\n(.*?)(?=^## |\Z)", text, re.M | re.S)
    if not m:
        raise Skip("no field table")
    rows = [l for l in m.group(1).splitlines() if l.startswith("|")]
    if len(rows) < 2:
        raise Skip("empty field table")
    head = [c.strip() for c in rows[0].strip("|").split("|")]
    if head != ["#", "bits", "type", "name", "meaning"]:
        raise Skip(f"field table columns {head}")
    out = []
    for r in rows[2:]:
        cells = [c.strip() for c in r.strip().strip("|").split("|")]
        if len(cells) < 5:
            raise Skip(f"short row {r!r}")
        cells = cells[:4] + ["|".join(cells[4:])]
        out.append(cells)
    if not out:
        raise Skip("no fields")
    # A message with no payload is written as one 0-bit `(empty)` row.
    if len(out) == 1 and out[0][3].strip("`") == "(empty)" and out[0][1].strip("`") == "0":
        return []
    return out


# ---------------------------------------------------------------- model

SCALAR_UNSIGNED = {"bits", "u8", "u16", "u32", "u64", "uint"}
SCALAR_SIGNED = {"s32", "i32", "s16", "i16", "s8", "i8", "int"}


def rust_uint(n):
    return "u8" if n <= 8 else "u16" if n <= 16 else "u32" if n <= 32 else "u64"


def rust_int(n):
    return "i8" if n <= 8 else "i16" if n <= 16 else "i32" if n <= 32 else "i64"


def ident(name):
    name = name.strip("`").strip()
    if not re.fullmatch(r"[a-z_][a-z0-9_]*", name):
        raise Skip(f"field name {name!r}")
    return name


def rid(name):
    return f"r#{name}" if name in RUST_KEYWORDS else name


def doc(meaning):
    t = re.sub(r"\s*`\[(?:code|table|lua|unproven|capture)[^\]]*\]`", "", meaning)
    t = re.sub(r"\s*\[(?:code|table|lua|capture)(?:\]\[(?:code|table|lua|capture))*\]", "", t)
    return t.strip()


class Field:
    """kind: 'uint' | 'int' | 'bool' | 'f32' | 'vec'"""

    def __init__(self, name, kind, bits=0, rust="", doc="", elem=None, count=None):
        self.name, self.kind, self.bits, self.rust, self.doc = name, kind, bits, rust, doc
        self.elem = elem  # for vec: ('uint'|'int'|'f32'|'struct', bits, rust)
        self.count = count  # for vec: the count Field


def parse_fields(rows, structs):
    fields = []
    counts = {}
    for num, bits, ty, name, meaning in rows:
        name = ident(name)
        ty = ty.strip("`").strip()
        bits = bits.strip("`").strip()
        d = doc(meaning)
        m = re.fullmatch(r"(\w+) x (\d+|struct)", bits)
        if m:
            cname = m.group(1)
            if cname not in counts:
                raise Skip(f"`{name}` counted by unknown field `{cname}`")
            cf = counts.pop(cname)
            tm = re.fullmatch(r"(\w+)\[(\w+)\]", ty)
            if not tm or tm.group(2) != cname:
                raise Skip(f"array type {ty!r}")
            et = tm.group(1)
            if m.group(2) == "struct":
                if et not in structs:
                    raise Skip(f"unknown struct {et}")
                elem = ("struct", 0, et)
            else:
                eb = int(m.group(2))
                if et == "f32" and eb == 32:
                    elem = ("f32", 32, "f32")
                elif et in SCALAR_UNSIGNED:
                    elem = ("uint", eb, rust_uint(eb))
                elif et in SCALAR_SIGNED:
                    elem = ("int", eb, rust_int(eb))
                else:
                    raise Skip(f"array element {et!r}")
            fields.remove(cf)
            fields.append(Field(name, "vec", doc=d, elem=elem, count=cf))
            continue
        if not bits.isdigit():
            raise Skip(f"field `{name}` bits {bits!r}")
        n = int(bits)
        if ty == "bool" and n == 1:
            f = Field(name, "bool", 1, "bool", d)
        elif ty == "f32" and n == 32:
            f = Field(name, "f32", 32, "f32", d)
        elif ty in SCALAR_UNSIGNED and 1 <= n <= 64:
            f = Field(name, "uint", n, rust_uint(n), d)
        elif ty in SCALAR_SIGNED and 2 <= n <= 64:
            f = Field(name, "int", n, rust_int(n), d)
        else:
            raise Skip(f"field `{name}` type {ty!r} ({bits} bits)")
        fields.append(f)
        if f.kind == "uint":
            counts[name] = f
    return fields


class Msg:
    def __init__(self, opcode, name, status, spec_file, read_fn, handler, fields, selector=None):
        self.opcode, self.name, self.status, self.spec_file = opcode, name, status, spec_file
        self.read_fn, self.handler, self.fields = read_fn, handler, fields
        # `None` for S2C; the `0x038C` selector for C2S.
        self.selector = selector


def load_ext(imported, structs, index):
    have = {op for _, op in imported}
    names = {n for n, _ in imported} | structs
    msgs, skipped = [], []
    for fn in sorted(os.listdir(SPEC)):
        m = re.match(r"(0x[0-9A-F]{4})-(\w+)\.md$", fn)
        if not m:
            continue
        op = int(m.group(1), 16)
        if op in have:
            continue
        try:
            text = read(os.path.join(SPEC, fn))
            fm = front_matter(text)
            name = fm.get("name", m.group(2))
            direction = fm.get("direction")
            row = index.get(op)
            selector = None
            if direction == "S2C":
                if not row or not row.get("world_handlers"):
                    raise Skip("no in-world handler in INDEX-opcodes.tsv")
                read_fn = fm.get("client_functions.read", row.get("read_fn", ""))
                handler = fm.get("client_functions.handler", "")
            elif direction == "C2S":
                if not row or not row.get("world_senders"):
                    raise Skip("no in-world sender in INDEX-opcodes.tsv")
                found = set(re.findall(r"`0x038C`[^\n]{0,40}?selector `?(\d+)`?", text))
                if len(found) != 1:
                    raise Skip("no single 0x038C selector in the spec")
                selector = int(found.pop())
                read_fn = fm.get("client_functions.write", row.get("write_fn", ""))
                handler = fm.get("client_functions.sender", "")
            else:
                raise Skip(f"direction {direction}")
            if name in names:
                raise Skip(f"name {name} already defined")
            fields = parse_fields(field_rows(text), structs)
            msgs.append(Msg(op, name, fm.get("status", "?"), fn, read_fn, handler, fields, selector))
        except Skip as e:
            skipped.append((fn, str(e)))
    return msgs, skipped


# ---------------------------------------------------------------- emit


def min_bits(msg):
    parts = []
    for f in msg.fields:
        if f.kind == "vec":
            parts.append(str(f.count.bits))
        else:
            parts.append(str(f.bits))
    return " + ".join(parts) if parts else "0"


def emit_message(msg):
    L = []
    c2s = msg.selector is not None
    L.append(f"/// 0x{msg.opcode:04X} {msg.name} ({'C2S' if c2s else 'S2C'}).")
    L.append("///")
    L.append(f"/// Spec: `spec/protocol/{msg.spec_file}` (status {msg.status}).")
    fns = []
    if msg.read_fn:
        fns.append(f"{'write' if c2s else 'read'} `{msg.read_fn}`")
    if msg.handler:
        fns.append(f"{'sender' if c2s else 'handler'} `{msg.handler}`")
    if fns:
        L.append("///")
        L.append(f"/// Client functions: {'; '.join(fns)}.")
    L.append("#[derive(Debug, Clone, Default, PartialEq)]")
    L.append(f"pub struct {msg.name} {{")
    for f in msg.fields:
        for line in (f.doc or "").splitlines() or [""]:
            if line:
                L.append(f"    /// {line}")
        if f.kind == "vec":
            L.append(f"    /// Wire: a {f.count.bits}-bit count (`{f.count.name}`), then the elements.")
            L.append(f"    pub {rid(f.name)}: Vec<{f.elem[2]}>,")
        else:
            if f.kind != "bool":
                L.append(f"    /// Wire: {f.bits} bits.")
            L.append(f"    pub {rid(f.name)}: {f.rust},")
    L.append("}")
    L.append("")
    L.append(f"impl Wire for {msg.name} {{")
    L.append(f"    const MIN_BITS: usize = {min_bits(msg)};")
    L.append("")
    L.append("    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {")
    if not msg.fields:
        L.append("        let _ = w;")
    for f in msg.fields:
        n = rid(f.name)
        path = f"{msg.name}.{f.name}"
        if f.kind == "uint":
            if f.rust == "u64":
                L.append(f"        w.put(self.{n}, {f.bits});")
            elif f.bits in (8, 16, 32):
                L.append(f"        w.put(self.{n} as u64, {f.bits});")
            else:
                L.append(f'        w.write_uint(self.{n} as u64, {f.bits}, "{path}")?;')
        elif f.kind == "int":
            L.append(f'        w.write_int(self.{n} as i64, {f.bits}, "{path}")?;')
        elif f.kind == "bool":
            L.append(f"        w.write_bool(self.{n});")
        elif f.kind == "f32":
            L.append(f"        w.write_f32(self.{n});")
        else:
            c = f.count
            L.append(f'        w.write_count(self.{n}.len(), {c.bits}, "{msg.name}.{c.name}")?;')
            L.append(f"        for e in self.{n}.iter() {{")
            k, eb, et = f.elem
            if k == "struct":
                L.append("            (*e).encode(w)?;")
            elif k == "f32":
                L.append("            w.write_f32(*e);")
            elif k == "uint":
                v = "*e" if et == "u64" else "*e as u64"
                L.append(f'            w.write_uint({v}, {eb}, "{msg.name}.{f.name}")?;')
            else:
                L.append(f'            w.write_int(*e as i64, {eb}, "{msg.name}.{f.name}")?;')
            L.append("        }")
    L.append("        Ok(())")
    L.append("    }")
    L.append("")
    L.append("    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {")
    if not msg.fields:
        L.append("        let _ = r;")
    for f in msg.fields:
        if f.kind == "uint":
            cast = "" if f.rust == "u64" else f" as {f.rust}"
            L.append(f"        let f_{f.name} = r.read_bits({f.bits})?{cast};")
        elif f.kind == "int":
            L.append(f"        let f_{f.name} = r.read_int({f.bits})? as {f.rust};")
        elif f.kind == "bool":
            L.append(f"        let f_{f.name} = r.read_bool()?;")
        elif f.kind == "f32":
            L.append(f"        let f_{f.name} = r.read_f32()?;")
        else:
            c = f.count
            k, eb, et = f.elem
            elem_min = f"<{et} as Wire>::MIN_BITS" if k == "struct" else str(eb)
            L.append(f'        let n_{c.name} = r.read_count({c.bits}, {elem_min}, "{msg.name}.{c.name}")?;')
            L.append(f"        let mut f_{f.name} = Vec::with_capacity(n_{c.name});")
            if k == "struct":
                read = f"{et}::decode(r)?"
            elif k == "f32":
                read = "r.read_f32()?"
            elif k == "uint":
                read = f"r.read_bits({eb})?" + ("" if et == "u64" else f" as {et}")
            else:
                read = f"r.read_int({eb})? as {et}"
            L.append(f"        for _ in 0..n_{c.name} {{ f_{f.name}.push({read}); }}")
    inits = ", ".join(f"{rid(f.name)}: f_{f.name}" for f in msg.fields)
    L.append(f"        Ok(Self {{ {inits} }})")
    L.append("    }")
    L.append("}")
    L.append("")
    L.append(f"impl Message for {msg.name} {{")
    L.append(f"    const OPCODE: u16 = 0x{msg.opcode:04X};")
    L.append(f'    const NAME: &\'static str = "{msg.name}";')
    L.append(f"    const DIRECTION: Direction = Direction::{'C2s' if msg.selector is not None else 'S2c'};")
    L.append("}")
    L.append("")
    return "\n".join(L)


def emit_ext_messages(msgs):
    out = [HEADER]
    out.append("//! Messages whose specs were written after the imported codec (`tools/gen_wire.py`).\n")
    out.append("use crate::bits::{BitReader, BitWriter};")
    out.append("use crate::error::{DecodeError, EncodeError};")
    out.append("use crate::{Direction, Message, Wire};")
    out.append("#[allow(unused_imports)]")
    out.append("use super::structs::*;")
    out.append("")
    for m in msgs:
        out.append(emit_message(m))
    return "\n".join(out).rstrip("\n") + "\n"


def emit_ext_arb(msgs):
    out = [HEADER]
    out.append("use crate::testutil::{Arb, Gen};")
    out.append("use super::ext_messages::*;")
    out.append("#[allow(unused_imports)]")
    out.append("use super::structs::*;")
    out.append("")
    for m in msgs:
        out.append(f"impl Arb for {m.name} {{")
        out.append("    fn arb(g: &mut Gen) -> Self {")
        if not m.fields:
            out.append("        let _ = g;")
        for f in m.fields:
            if f.kind == "uint":
                cast = "" if f.rust == "u64" else f" as {f.rust}"
                out.append(f"        let f_{f.name} = g.uint({f.bits}){cast};")
            elif f.kind == "int":
                out.append(f"        let f_{f.name} = g.int({f.bits}) as {f.rust};")
            elif f.kind == "bool":
                out.append(f"        let f_{f.name} = g.bool();")
            elif f.kind == "f32":
                out.append(f"        let f_{f.name} = g.f32();")
            else:
                k, eb, et = f.elem
                gen = {"struct": f"{et}::arb(g)", "f32": "g.f32()", "uint": f"g.uint({eb})" + ("" if et == "u64" else f" as {et}"), "int": f"g.int({eb}) as {et}"}[k]
                out.append(f"        let n_{f.count.name} = g.len({f.count.bits});")
                out.append(f"        let f_{f.name} = (0..n_{f.count.name}).map(|_| {gen}).collect();")
        inits = ", ".join(f"{rid(f.name)}: f_{f.name}" for f in m.fields)
        out.append(f"        Self {{ {inits} }}")
        out.append("    }")
        out.append("}")
        out.append("")
    return "\n".join(out).rstrip("\n") + "\n"


def snake(name):
    return re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower()


def emit_ext_tests(msgs):
    out = [HEADER]
    out.append("use crate::testutil::roundtrip;")
    out.append("use super::ext_messages::*;")
    out.append("")
    for m in msgs:
        out.append("#[test]")
        out.append(f"fn roundtrip_{m.opcode:04x}_{snake(m.name)}() {{")
        out.append(f"    roundtrip::<{m.name}>();")
        out.append("}")
        out.append("")
    return "\n".join(out).rstrip("\n") + "\n"


def emit_any(names, has_ext):
    L = [HEADER]
    L.append("use crate::bits::{BitReader, BitWriter};")
    L.append("use crate::error::{DecodeError, EncodeError};")
    L.append("use crate::frame;")
    L.append("use crate::{Message, Wire};")
    L.append("use super::messages::*;")
    if has_ext:
        L.append("use super::ext_messages::*;")
    L.append("")
    L.append("/// Every generated message, for decoding by opcode.")
    L.append("#[derive(Debug, Clone, PartialEq)]")
    L.append("pub enum AnyMessage {")
    L += [f"    {n}({n})," for n in names]
    L.append("}")
    L.append("")
    L.append("impl AnyMessage {")
    L.append("    /// Decode `payload` as the message `opcode` names; only pad bits may follow it.")
    L.append("    pub fn decode(opcode: u16, payload: &[u8]) -> Result<Self, DecodeError> {")
    L.append("        let mut r = BitReader::new(payload);")
    L.append("        let m = match opcode {")
    L += [f"            {n}::OPCODE => Self::{n}({n}::decode(&mut r)?)," for n in names]
    L.append("            _ => return Err(DecodeError::UnknownOpcode(opcode)),")
    L.append("        };")
    L.append("        r.finish()?;")
    L.append("        Ok(m)")
    L.append("    }")
    L.append("")
    L.append("    pub fn opcode(&self) -> u16 {")
    L.append("        match self {")
    L += [f"            Self::{n}(_) => {n}::OPCODE," for n in names]
    L.append("        }")
    L.append("    }")
    L.append("")
    L.append("    pub fn name(&self) -> &'static str {")
    L.append("        match self {")
    L += [f"            Self::{n}(_) => {n}::NAME," for n in names]
    L.append("        }")
    L.append("    }")
    L.append("")
    L.append("    pub fn encode_payload(&self) -> Result<Vec<u8>, EncodeError> {")
    L.append("        let mut w = BitWriter::new();")
    L.append("        match self {")
    L += [f"            Self::{n}(m) => m.encode(&mut w)?," for n in names]
    L.append("        }")
    L.append("        Ok(w.into_bytes())")
    L.append("    }")
    L.append("")
    L.append("    pub fn encode_frame(&self) -> Result<Vec<u8>, EncodeError> {")
    L.append("        frame::frame_bytes(self.opcode(), &self.encode_payload()?)")
    L.append("    }")
    L.append("}")
    for n in names:
        L.append("")
        L.append(f"impl From<{n}> for AnyMessage {{")
        L.append(f"    fn from(m: {n}) -> Self {{")
        L.append(f"        Self::{n}(m)")
        L.append("    }")
        L.append("}")
    return "\n".join(L) + "\n"


def emit_router(text, msgs):
    ext_ops = {m.opcode for m in msgs}
    head, sep, rest = text.partition("pub static ROUTES: &[Route] = &[\n")
    if not sep:
        raise SystemExit("router.rs: no ROUTES table")
    body, sep2, tail = rest.partition("];\n")
    routes = {}
    for line in body.splitlines():
        m = re.match(r"    Route \{ opcode: (0x[0-9A-F]{4}),", line)
        if not m:
            raise SystemExit(f"router.rs: unexpected line {line!r}")
        op = int(m.group(1), 16)
        if op not in ext_ops and not line.endswith("// ext"):
            routes[op] = line
    for m in msgs:
        if m.selector is None:
            route = ("S2c", "None", "0x03DC", "true", "false")
        else:
            route = ("C2s", f"Some({m.selector})", "0x038C", "false", "true")
        routes[m.opcode] = (
            f'    Route {{ opcode: 0x{m.opcode:04X}, name: "{m.name}", direction: Direction::{route[0]}, scope: Scope::Session, '
            f"selector: {route[1]}, states: &[ConnState::World], carriers: &[{route[2]}], next_state: None, "
            f"client_reads: {route[3]}, client_writes: {route[4]} }},"
        )
    lines = [routes[op] for op in sorted(routes)]
    return head + sep + "\n".join(lines) + "\n" + sep2 + tail


def emit_mod():
    return HEADER + """
//! Generated message and structure codecs (from the specs in spec/protocol/).
//! `ext_*` and the lists in `any` and `router` come from `tools/gen_wire.py`.

pub mod any;
pub mod ext_messages;
pub mod messages;
pub mod router;
pub mod structs;

#[cfg(test)]
mod arb;
#[cfg(test)]
mod ext_arb;
#[cfg(test)]
mod ext_tests;
#[cfg(test)]
mod tests;
"""


def main():
    check = "--check" in sys.argv
    imported = imported_messages()
    structs = struct_names()
    msgs, skipped = load_ext(imported, structs, index_rows())
    changed = []

    names = [n for n, _ in imported] + [m.name for m in msgs]
    write(os.path.join(GEN, "any.rs"), emit_any(names, bool(msgs)), check, changed)
    router = os.path.join(GEN, "router.rs")
    write(router, emit_router(read(router), msgs), check, changed)
    write(os.path.join(GEN, "ext_messages.rs"), emit_ext_messages(msgs), check, changed)
    write(os.path.join(GEN, "ext_arb.rs"), emit_ext_arb(msgs), check, changed)
    write(os.path.join(GEN, "ext_tests.rs"), emit_ext_tests(msgs), check, changed)
    write(os.path.join(GEN, "mod.rs"), emit_mod(), check, changed)

    print(f"{len(msgs)} extension message(s); {len(skipped)} spec(s) without a codec skipped")
    if "--list-skipped" in sys.argv:
        for fn, why in skipped:
            print(f"  skip {fn}: {why}")
    if check and changed:
        print("out of date: " + ", ".join(changed))
        sys.exit(1)
    for c in changed:
        print(f"wrote {c}")


if __name__ == "__main__":
    main()
