#!/usr/bin/env python3
"""Generate openstar-wire codecs for the specs the imported codec lacks.

The codec in `crates/wire/src/generated/{messages,structs,arb,tests}.rs` was
generated from `spec/protocol` by a tool that is not part of this repository.
This script covers the specs written since: for every `spec/protocol/0x*.md`
whose opcode `messages.rs` does not define, it reads the spec's field table and,
when the layout is one it can express, writes

- `generated/ext_messages.rs`: the message structs, `Wire` and `Message` impls;
- `generated/ext_structs.rs`: the nested structs of `spec/protocol/_STRUCTS.md`
  those messages reach that `structs.rs` lacks (parsed from each `## Name`
  section's first field table), each after the structs it contains;
- `generated/ext_arb.rs`, `generated/ext_tests.rs`: round-trip tests of both;
- `generated/mod.rs`: the module list;

and regenerates the two files that list every message:

- `generated/any.rs`: `AnyMessage`, from the messages of `messages.rs` (in
  their order) followed by the extension messages;
- `generated/router.rs`: `ROUTES`, the imported routes plus one per extension
  message, sorted by opcode.

With no extension messages, `any.rs` and `router.rs` come out byte for byte as
imported (`--check` verifies that the files on disk are what this script
writes).

Layouts handled:

- scalar fields (`bits`/`u8`/`u16`/`u32`/`u64` unsigned, `s32`/`i32` signed,
  `bool`, `f32`);
- one struct (bits `struct`, type the struct's name);
- a wide string (bits `str`, type `wstring`: `read_wstring` / `write_wstring`,
  `FUN_140336a40` / `FUN_140336040`);
- a fixed-length array, `[T; N]` (`N x B` or `B × N` typed `T[N]`, `N x struct`
  typed `S[N]`, `N x str` typed `wstring[N]`; N <= 32);
- `N bytes` typed `u8[N]`: `[u8; N]` through the bit cursor, unaligned
  (`FUN_140337160` / `FUN_1403360d0`, `read_bytes_into` / `write_bytes`;
  N <= 32);
- an unsigned count, then lists of that many scalars or structs (`count x B`,
  `B × count`, `count x struct`, `count bytes`). A count written just before
  its only list becomes the list's length; otherwise (fields between them,
  or several lists sharing it, which must then have equal lengths) it stays
  in place.
- a tagged union (bits `union`, type `Union[tag]`, written in place of the
  `tag` field just before it): the `## Name` section's variant table
  (`| type | body struct | name | ... |`) gives each tag's body struct and
  variant name. The union becomes an enum in `ext_structs.rs` with the
  imported unions' interface (`tag`, `encode_body`, `decode_body`), and the
  tag field is not a member of the struct.

A struct is the one `structs.rs` defines under that name; or the `structs.rs`
struct whose doc names first the section's `read FUN_...` (the same codec
under an older name); or else generated from `_STRUCTS.md`. S2C messages
are taken when `spec/INDEX-opcodes.tsv` lists an in-world handler or the spec's
front matter names a `world dispatcher case` as the handler (route: state
`World`, carrier `0x03DC`), or when they are account messages: opcodes
`0x0966..=0x0980`, which `FUN_140014f10` (`0x1400155a0`) hands to the account
item manager's handler `FUN_140003fb0` in every state once the manager exists,
and whose spec names that handler or `dispatcher` (route: states `RealmSelect`,
`CharacterSelect` and `World`, carrier `0x03DC`, as the imported 0x0973), and likewise the generic unlock
messages `0x0981..=0x0985`, which `FUN_140014f10` hands to the unlock manager's handler `FUN_140452670` in the
same states and whose spec names that handler, and the store messages `0x0987..=0x0991`, which it hands to the store
manager's dispatcher `FUN_14044b630` in the same states and whose spec names that dispatcher, and 0x0763, which
`FUN_140014f10` handles itself; C2S messages when the index lists an in-world sender
or their spec's front matter names a `sender`, and the spec names the message's
`0x038C` selector (route: state `World`, carrier `0x038C`, that selector). Everything else is reported as skipped, with the reason.

An imported message whose layout the imported codec got short is superseded:
its opcode is listed in `SUPERSEDED`, and its spec is generated like an
extension one (its imported struct stays in `messages.rs`, unused by `any.rs`
and `router.rs`, and its imported round trip in `tests.rs` is rewritten to
`roundtrip_codec`, which leaves `AnyMessage` out). 0x056F: the imported
`InputKeySet` stops after the record count and skips the `KeyBindingEntry`
records the spec gives.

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

# Imported messages generated from their spec instead (see the module doc).
SUPERSEDED = {0x056F}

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


def struct_readers():
    """`structs.rs` struct -> the client function its doc names first (its reader)."""
    out = {}
    text = read(os.path.join(GEN, "structs.rs"))
    for m in re.finditer(r"((?:^///.*\n)+)(?:^#\[.*\n)*^pub struct (\w+)", text, re.M):
        f = re.search(r"FUN_[0-9a-f]+", m.group(1))
        if f:
            out[m.group(2)] = f.group(0)
    return out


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


def table_cells(rows):
    """The cells of a `# | bits | type | name | meaning` table's rows (header first)."""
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
    return out


def field_rows(text):
    m = re.search(r"^## Fields in wire order\n(.*?)(?=^## |\Z)", text, re.M | re.S)
    if not m:
        raise Skip("no field table")
    out = table_cells([l for l in m.group(1).splitlines() if l.startswith("|")])
    # A message with no payload is written as one `(empty)` row, its bits `0` or `-`.
    if len(out) == 1 and out[0][3].strip("`") == "(empty)" and out[0][1].strip("`") in ("0", "-"):
        return []
    return out


def struct_sections():
    """`## Name` section of `_STRUCTS.md` -> (its first field table's rows, its first paragraph, the rows of
    its union variant table: the first later table whose second column is `body struct`)."""
    out = {}
    text = read(os.path.join(SPEC, "_STRUCTS.md"))
    for m in re.finditer(r"^## (\w+)\n(.*?)(?=^## |\Z)", text, re.M | re.S):
        rows, intro, variants = [], "", []
        state = "fields"
        for line in m.group(2).splitlines():
            if state == "fields":
                if line.startswith("|"):
                    rows.append(line)
                elif rows:
                    state = "after"
                elif line.strip() and not intro:
                    intro = line.strip()
            elif state == "after":
                cells = [c.strip() for c in line.strip().strip("|").split("|")] if line.startswith("|") else []
                if len(cells) > 1 and cells[1] == "body struct":
                    variants.append(line)
                    state = "variants"
            elif line.startswith("|"):
                variants.append(line)
            else:
                break
        out[m.group(1)] = (rows, intro, variants)
    return out


def variant_rows(rows):
    """The (tag, body struct, variant name) of a `| type | body struct | name | ... |` table's rows."""
    out = []
    for r in rows[2:]:
        cells = [c.strip().strip("`") for c in r.strip().strip("|").split("|")]
        if len(cells) < 3 or not cells[0].isdigit():
            raise Skip(f"variant row {r!r}")
        if not re.fullmatch(r"[A-Z]\w*", cells[1]) or not re.fullmatch(r"[A-Z]\w*", cells[2]):
            raise Skip(f"variant row {r!r}")
        out.append((int(cells[0]), cells[1], cells[2]))
    if not out:
        raise Skip("empty variant table")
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
    """kind: 'uint' | 'int' | 'bool' | 'f32' | 'vec' | 'count' | 'struct' | 'wstring' | 'array' | 'bytes' | 'union'

    A `vec` is a list whose length is a count field: `inline` when the count is
    written just before it and counts nothing else (the count is then not a
    field of its own), else the count stays in place as a `count` field that
    holds its `users`. An `array` has a fixed length `n`; `bytes` is `n` raw
    bytes (`FUN_140337160` / `FUN_1403360d0`, unaligned). A `union` is written
    as its `bits`-bit tag (the field `tag`) and the body of the variant that
    tag selects; `variants` holds each variant's (tag, name, body struct).
    """

    def __init__(self, name, kind, bits=0, rust="", doc="", elem=None, count=None, n=0):
        self.name, self.kind, self.bits, self.rust, self.doc = name, kind, bits, rust, doc
        self.elem = elem  # vec / array: ('uint'|'int'|'f32'|'bool'|'struct'|'wstring', bits, rust)
        self.count = count  # vec: the count Field
        self.n = n  # array / bytes: the fixed length
        self.inline = True  # vec: the count is written with the list
        self.users = []  # count: the vecs it counts
        self.tag = None  # union: the tag field's name
        self.variants = []  # union: (tag, variant name, body struct)


def scalar_elem(et, eb):
    """The element of a list or array of `eb`-bit `et` values."""
    if et == "f32" and eb == 32:
        return ("f32", 32, "f32")
    if et == "bool" and eb == 1:
        return ("bool", 1, "bool")
    if et in SCALAR_UNSIGNED and 1 <= eb <= 64:
        return ("uint", eb, rust_uint(eb))
    if et in SCALAR_SIGNED and 2 <= eb <= 64:
        return ("int", eb, rust_int(eb))
    raise Skip(f"array element {et!r} ({eb} bits)")


def parse_fields(rows, resolve, variants=None):
    """The fields of a field table. `resolve(name)` gives the Rust type of a
    struct the generated code can use (from `structs.rs` or generated into
    `ext_structs.rs`), or raises `Skip`. `variants` are the rows of the
    section's union variant table, if it has one."""
    fields = []
    counts = {}
    for num, bits, ty, name, meaning in rows:
        name = ident(name)
        ty = ty.strip("`").strip()
        bits = bits.strip("`").strip()
        d = doc(meaning)
        # A fixed-length array: `N x B` (or `B × N`), `N x struct`, `N x str`, typed `T[N]`.
        tm = re.fullmatch(r"(\w+)\[(\d+)\]", ty)
        if tm and not re.fullmatch(r"\d+ bytes", bits):
            et, n = tm.group(1), int(tm.group(2))
            m = re.fullmatch(r"(\w+) [x×] (\w+)", bits)
            if not m or str(n) not in (m.group(1), m.group(2)):
                raise Skip(f"field `{name}` bits {bits!r} for {ty}")
            eb = m.group(2) if m.group(1) == str(n) else m.group(1)
            if eb == "struct":
                elem = ("struct", 0, resolve(et))
            elif eb == "str":
                if et != "wstring":
                    raise Skip(f"field `{name}` str type {et!r}")
                elem = ("wstring", 0, "WString")
            elif eb.isdigit():
                elem = scalar_elem(et, int(eb))
            else:
                raise Skip(f"field `{name}` bits {bits!r}")
            if n == 0 or n > 32:
                raise Skip(f"field `{name}` array length {n}")
            fields.append(Field(name, "array", rust=f"[{elem[2]}; {n}]", doc=d, elem=elem, n=n))
            continue
        # A counted list: `count x B` / `count x struct` (or `B × count`), typed `T[count]` or `T[]`;
        # `count bytes` typed `u8[count]`.
        m = re.fullmatch(r"(\w+) [x×] (\d+|struct)", bits)
        mr = re.fullmatch(r"(\d+) [x×] ([a-z_]\w*)", bits)
        mb = re.fullmatch(r"([a-z_]\w*) bytes", bits)
        if m or mr or mb:
            if mb:
                cname, eb = mb.group(1), "8"
            elif m:
                cname, eb = m.group(1), m.group(2)
            else:
                cname, eb = mr.group(2), mr.group(1)
            if cname not in counts:
                raise Skip(f"`{name}` counted by unknown field `{cname}`")
            cf = counts[cname]
            tm = re.fullmatch(r"(\w+)\[(\w*)\]", ty)
            if not tm or tm.group(2) not in (cname, ""):
                raise Skip(f"array type {ty!r}")
            et = tm.group(1)
            if mb and et != "u8":
                raise Skip(f"array type {ty!r}")
            if eb == "struct":
                elem = ("struct", 0, resolve(et))
            else:
                elem = scalar_elem(et, int(eb))
                if elem[0] == "bool":
                    raise Skip(f"array element {et!r} ({eb} bits)")
            f = Field(name, "vec", doc=d, elem=elem, count=cf)
            if not cf.users and fields and fields[-1] is cf:
                fields.remove(cf)
            else:
                f.inline = False
                if cf.users and cf.users[0].inline:
                    # The count was taken as the first list's own: put it back as a field.
                    first = cf.users[0]
                    first.inline = False
                    fields.insert(fields.index(first), cf)
                cf.kind = "count"
            cf.users.append(f)
            fields.append(f)
            continue
        if bits == "struct":
            fields.append(Field(name, "struct", rust=resolve(ty), doc=d))
            continue
        if bits == "union":
            um = re.fullmatch(r"([A-Z]\w*)\[([a-z_]\w*)\]", ty)
            if not um:
                raise Skip(f"field `{name}` union type {ty!r}")
            if not variants:
                raise Skip(f"field `{name}`: union without a variant table")
            tag = fields[-1] if fields else None
            if tag is None or tag.kind != "uint" or tag.name != um.group(2) or tag.bits > 32:
                raise Skip(f"field `{name}`: union tag `{um.group(2)}` is not the unsigned field just before it")
            f = Field(name, "union", tag.bits, um.group(1), d)
            f.tag = tag.name
            for t, body, vname in variant_rows(variants):
                if t >= 1 << tag.bits or any(v[0] == t or v[1] == vname for v in f.variants):
                    raise Skip(f"field `{name}`: variant {t} {vname}")
                f.variants.append((t, vname, resolve(body)))
            fields.remove(tag)
            counts.pop(tag.name, None)
            fields.append(f)
            continue
        if bits == "str":
            if ty != "wstring":
                raise Skip(f"field `{name}` str type {ty!r}")
            fields.append(Field(name, "wstring", rust="WString", doc=d))
            continue
        m = re.fullmatch(r"(\d+) bytes", bits)
        if m:
            n = int(m.group(1))
            if ty != f"u8[{n}]" or not 1 <= n <= 32:
                raise Skip(f"field `{name}` bytes type {ty!r}")
            fields.append(Field(name, "bytes", rust=f"[u8; {n}]", doc=d, n=n))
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
    for f in fields:
        if f.kind == "count" and f.bits > 32:
            raise Skip(f"count `{f.name}` of {f.bits} bits")
    return fields


def struct_fields(fields):
    """The fields that are members of the Rust struct (not the shared counts)."""
    return [f for f in fields if f.kind != "count"]


class Msg:
    def __init__(self, opcode, name, status, spec_file, read_fn, handler, fields, selector=None, account=False):
        self.opcode, self.name, self.status, self.spec_file = opcode, name, status, spec_file
        self.read_fn, self.handler, self.fields = read_fn, handler, fields
        # `None` for S2C; the `0x038C` selector for C2S.
        self.selector = selector
        # An account message (`0x0966..=0x0980`, handled by `FUN_140003fb0` in every state), or a generic unlock
        # message (`0x0981..=0x0985`, handled by `FUN_140452670` in every state), or 0x0763 (`FUN_140014f10`).
        self.account = account
        # An S2C message the client also sends (its spec names a `sender`): the route's `client_writes`.
        self.client_sends = False


class ExtStruct:
    def __init__(self, name, fields, intro):
        self.name, self.fields, self.intro = name, fields, intro


class ExtUnion:
    """The enum of a union field `field` of the struct `owner`."""

    def __init__(self, owner, field):
        self.name, self.owner, self.field = field.rust, owner, field
        self.fields = []


class Structs:
    """The structs a field table may name: those `structs.rs` defines, and the
    `_STRUCTS.md` sections whose layout this script can express (generated
    into `ext_structs.rs` when a generated message reaches them). A section
    whose reader `structs.rs` already decodes under another name (the struct
    whose doc names the same client function first) is that struct."""

    def __init__(self, existing, taken):
        self.existing = existing
        self.taken = taken
        self.sections = struct_sections()
        self.parsed = {}  # name -> ExtStruct | Skip
        self.unions = {}  # union enum name -> ExtUnion
        self.stack = []
        by_reader = {}
        for n, f in struct_readers().items():
            by_reader.setdefault(f, []).append(n)
        self.alias = {}
        for name, (rows, intro, _) in self.sections.items():
            r = re.match(r"`read (FUN_[0-9a-f]+)", intro)
            if name not in existing and r and len(by_reader.get(r.group(1), [])) == 1:
                self.alias[name] = by_reader[r.group(1)][0]

    def resolve(self, name):
        if name in self.existing:
            return name
        if name in self.alias:
            return self.alias[name]
        got = self.parsed.get(name)
        if isinstance(got, ExtStruct):
            return name
        if isinstance(got, Skip):
            raise Skip(str(got))
        if name in self.stack:
            raise Skip(f"struct {name} contains itself")
        if name not in self.sections:
            raise Skip(f"unknown struct {name}")
        if name in self.taken:
            raise Skip(f"struct {name}: name taken by a message")
        rows, intro, variants = self.sections[name]
        self.stack.append(name)
        try:
            fields = parse_fields(table_cells(rows), self.resolve, variants)
            for f in fields:
                u = f.rust if f.kind == "union" else None
                if u and (u in self.existing or u in self.taken or u in self.sections or u in self.unions):
                    raise Skip(f"union name {u} taken")
                if u:
                    self.unions[u] = ExtUnion(name, f)
            self.parsed[name] = ExtStruct(name, fields, intro)
        except Skip as e:
            err = Skip(str(e) if str(e).startswith(("struct ", "unknown struct ")) else f"struct {name}: {e}")
            self.parsed[name] = err
            raise err
        finally:
            self.stack.pop()
        return name

    def used(self, msgs):
        """The generated structs the messages reach, each after the ones it contains."""
        order, seen = [], set()

        def visit(fields):
            for f in fields:
                if f.kind == "union":
                    for _, _, b in f.variants:
                        visit([Field("", "struct", rust=b)])
                    if f.rust not in seen:
                        seen.add(f.rust)
                        order.append(self.unions[f.rust])
                    continue
                t = f.rust if f.kind == "struct" else f.elem[2] if f.elem and f.elem[0] == "struct" else None
                if t and t not in self.existing and t not in seen:
                    seen.add(t)
                    st = self.parsed[t]
                    visit(st.fields)
                    order.append(st)

        for m in msgs:
            visit(m.fields)
        return order


def load_ext(imported, structs, index):
    have = {op for _, op in imported}
    names = {n for n, _ in imported} | structs.existing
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
            account = False
            if direction == "S2C":
                handler_doc = fm.get("client_functions.handler", "")
                dispatcher_doc = fm.get("client_functions.dispatcher", "")
                account = (0x0966 <= op <= 0x0980 and "FUN_140003fb0" in handler_doc + dispatcher_doc) or (
                    0x0981 <= op <= 0x0985 and "FUN_140452670" in handler_doc
                ) or (0x0987 <= op <= 0x0991 and "FUN_14044b630" in dispatcher_doc) or (
                    op == 0x0763 and "FUN_140014f10" in handler_doc
                )
                # The index lists no function for a message the world's dispatcher handles in its own body.
                inline = "world dispatcher case" in handler_doc
                if not account and not inline and (not row or not row.get("world_handlers")):
                    raise Skip("no in-world handler in INDEX-opcodes.tsv")
                read_fn = fm.get("client_functions.read") or (row or {}).get("read_fn", "")
                handler = fm.get("client_functions.handler", "")
            elif direction == "C2S":
                found = re.findall(r"`0x038C`[^\n]{0,40}?selector `?(0x[0-9A-Fa-f]+|\d+)`?", text)
                found = {int(s, 0) for s in found}
                # The index leaves out the senders of the account and store messages: their specs name them.
                if (not row or not row.get("world_senders")) and not (found and fm.get("client_functions.sender")):
                    raise Skip("no in-world sender in INDEX-opcodes.tsv, nor a sender and a selector in the spec")
                if len(found) != 1:
                    raise Skip("no single 0x038C selector in the spec")
                selector = found.pop()
                read_fn = fm.get("client_functions.write", row.get("write_fn", ""))
                handler = fm.get("client_functions.sender", "")
            else:
                raise Skip(f"direction {direction}")
            if name in names:
                raise Skip(f"name {name} already defined")
            fields = parse_fields(field_rows(text), structs.resolve)
            msg = Msg(op, name, fm.get("status", "?"), fn, read_fn, handler, fields, selector, account)
            msg.client_sends = direction == "S2C" and bool(fm.get("client_functions.sender"))
            msgs.append(msg)
        except Skip as e:
            skipped.append((fn, str(e)))
    return msgs, skipped


# ---------------------------------------------------------------- emit


def elem_min(elem):
    k, eb, et = elem
    if k == "struct":
        return f"<{et} as Wire>::MIN_BITS"
    if k == "wstring":
        return "8"
    return str(eb)


def min_bits(fields):
    parts = []
    for f in fields:
        if f.kind == "vec":
            if f.inline:
                parts.append(str(f.count.bits))
        elif f.kind == "struct":
            parts.append(f"<{f.rust} as Wire>::MIN_BITS")
        elif f.kind == "wstring":
            parts.append("8")
        elif f.kind == "array":
            parts.append(f"{f.n} * ({elem_min(f.elem)})")
        elif f.kind == "bytes":
            parts.append(str(f.n * 8))
        elif f.kind == "union":
            parts.append(f"{f.bits} + {f.rust}::MIN_BITS")
        else:
            parts.append(str(f.bits))
    return " + ".join(parts) if parts else "0"


def put_uint(v, bits, rust, path):
    """Writing the unsigned value `v` (a `rust` expression) in `bits` bits."""
    if rust == "u64":
        return f"w.put({v}, {bits});"
    if bits in (8, 16, 32):
        return f"w.put({v} as u64, {bits});"
    return f'w.write_uint({v} as u64, {bits}, "{path}")?;'


def write_elem(elem, path):
    """The statement writing one element `e` (a reference) of a fixed array."""
    k, eb, et = elem
    if k == "struct":
        return "(*e).encode(w)?;"
    if k == "wstring":
        return f'w.write_wstring(e, "{path}")?;'
    if k == "f32":
        return "w.write_f32(*e);"
    if k == "bool":
        return "w.write_bool(*e);"
    if k == "uint":
        return put_uint("*e", eb, et, path)
    return f'w.write_int(*e as i64, {eb}, "{path}")?;'


def read_elem(elem, path):
    """The expression reading one element of a fixed array."""
    k, eb, et = elem
    if k == "struct":
        return f"{et}::decode(r)?"
    if k == "wstring":
        return f'r.read_wstring("{path}")?'
    if k == "f32":
        return "r.read_f32()?"
    if k == "bool":
        return "r.read_bool()?"
    if k == "uint":
        return f"r.read_bits({eb})?" + ("" if et == "u64" else f" as {et}")
    return f"r.read_int({eb})? as {et}"


def arb_elem(elem):
    k, eb, et = elem
    return {
        "struct": f"{et}::arb(g)",
        "wstring": "g.wstring()",
        "f32": "g.f32()",
        "bool": "g.bool()",
        "uint": f"g.uint({eb})" + ("" if et == "u64" else f" as {et}"),
        "int": f"g.int({eb}) as {et}",
    }[k]


def emit_type(owner, fields, L):
    """The struct, its fields' docs, and its `Wire` impl, appended to `L`."""
    L.append("#[derive(Debug, Clone, Default, PartialEq)]")
    L.append(f"pub struct {owner} {{")
    for f in struct_fields(fields):
        for line in (f.doc or "").splitlines() or [""]:
            if line:
                L.append(f"    /// {line}")
        if f.kind == "vec":
            if f.inline:
                L.append(f"    /// Wire: a {f.count.bits}-bit count (`{f.count.name}`), then the elements.")
            else:
                L.append(f"    /// Wire: the elements; their number is the {f.count.bits}-bit count `{f.count.name}`.")
            L.append(f"    pub {rid(f.name)}: Vec<{f.elem[2]}>,")
        else:
            if f.kind in ("uint", "int", "f32"):
                L.append(f"    /// Wire: {f.bits} bits.")
            elif f.kind == "wstring":
                L.append("    /// Wire: a wide string.")
            elif f.kind == "array":
                e = "wide strings" if f.elem[0] == "wstring" else f"`{f.elem[2]}`" if f.elem[0] == "struct" else f"{f.elem[1]}-bit values"
                L.append(f"    /// Wire: {f.n} {e}.")
            elif f.kind == "bytes":
                L.append(f"    /// Wire: {f.n} raw bytes, unaligned.")
            elif f.kind == "union":
                L.append(f"    /// Wire: the {f.bits}-bit tag `{f.tag}`, then the body it selects.")
            L.append(f"    pub {rid(f.name)}: {f.rust},")
    L.append("}")
    L.append("")
    L.append(f"impl Wire for {owner} {{")
    L.append(f"    const MIN_BITS: usize = {min_bits(fields)};")
    L.append("")
    L.append("    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {")
    if not fields:
        L.append("        let _ = w;")
    for f in fields:
        n = rid(f.name)
        path = f"{owner}.{f.name}"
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
        elif f.kind == "struct":
            L.append(f"        self.{n}.encode(w)?;")
        elif f.kind == "wstring":
            L.append(f'        w.write_wstring(&self.{n}, "{path}")?;')
        elif f.kind == "bytes":
            L.append(f"        w.write_bytes(&self.{n});")
        elif f.kind == "union":
            L.append(f"        {put_uint(f'self.{n}.tag()', f.bits, 'u32', f'{owner}.{f.tag}')}")
            L.append(f"        self.{n}.encode_body(w)?;")
        elif f.kind == "array":
            L.append(f"        for e in self.{n}.iter() {{")
            L.append(f"            {write_elem(f.elem, path)}")
            L.append("        }")
        elif f.kind == "count":
            first = rid(f.users[0].name)
            L.append(f"        let n_{f.name} = self.{first}.len();")
            for u in f.users[1:]:
                L.append(
                    f"        if self.{rid(u.name)}.len() != n_{f.name} {{ return Err(EncodeError::CountMismatch "
                    f'{{ field: "{owner}.{f.name}", a: n_{f.name}, b: self.{rid(u.name)}.len() }}); }}'
                )
            L.append(f'        w.write_count(n_{f.name}, {f.bits}, "{owner}.{f.name}")?;')
        else:
            c = f.count
            if f.inline:
                L.append(f'        w.write_count(self.{n}.len(), {c.bits}, "{owner}.{c.name}")?;')
            L.append(f"        for e in self.{n}.iter() {{")
            k, eb, et = f.elem
            if k == "struct":
                L.append("            (*e).encode(w)?;")
            elif k == "f32":
                L.append("            w.write_f32(*e);")
            elif k == "uint":
                v = "*e" if et == "u64" else "*e as u64"
                L.append(f'            w.write_uint({v}, {eb}, "{owner}.{f.name}")?;')
            else:
                L.append(f'            w.write_int(*e as i64, {eb}, "{owner}.{f.name}")?;')
            L.append("        }")
    L.append("        Ok(())")
    L.append("    }")
    L.append("")
    L.append("    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {")
    if not fields:
        L.append("        let _ = r;")
    for f in fields:
        path = f"{owner}.{f.name}"
        if f.kind == "uint":
            cast = "" if f.rust == "u64" else f" as {f.rust}"
            L.append(f"        let f_{f.name} = r.read_bits({f.bits})?{cast};")
        elif f.kind == "int":
            L.append(f"        let f_{f.name} = r.read_int({f.bits})? as {f.rust};")
        elif f.kind == "bool":
            L.append(f"        let f_{f.name} = r.read_bool()?;")
        elif f.kind == "f32":
            L.append(f"        let f_{f.name} = r.read_f32()?;")
        elif f.kind == "struct":
            L.append(f"        let f_{f.name} = {f.rust}::decode(r)?;")
        elif f.kind == "wstring":
            L.append(f'        let f_{f.name} = r.read_wstring("{path}")?;')
        elif f.kind == "union":
            L.append(f"        let t_{f.tag} = r.read_bits({f.bits})?;")
            L.append(f'        let f_{f.name} = {f.rust}::decode_body(t_{f.tag}, r, "{path}")?;')
        elif f.kind == "bytes":
            L.append(f"        let mut f_{f.name} = [0u8; {f.n}];")
            L.append(f"        r.read_bytes_into(&mut f_{f.name})?;")
        elif f.kind == "array":
            e = read_elem(f.elem, path)
            L.append(f"        let f_{f.name} = [{', '.join([e] * f.n)}];")
        elif f.kind == "count":
            mins = " + ".join(f"({elem_min(u.elem)})" for u in f.users)
            L.append(f'        let n_{f.name} = r.read_count({f.bits}, {mins}, "{owner}.{f.name}")?;')
        else:
            c = f.count
            k, eb, et = f.elem
            if f.inline:
                em = f"<{et} as Wire>::MIN_BITS" if k == "struct" else str(eb)
                L.append(f'        let n_{c.name} = r.read_count({c.bits}, {em}, "{owner}.{c.name}")?;')
            L.append(f"        let mut f_{f.name} = Vec::with_capacity(n_{c.name});")
            if k == "struct":
                rd = f"{et}::decode(r)?"
            elif k == "f32":
                rd = "r.read_f32()?"
            elif k == "uint":
                rd = f"r.read_bits({eb})?" + ("" if et == "u64" else f" as {et}")
            else:
                rd = f"r.read_int({eb})? as {et}"
            L.append(f"        for _ in 0..n_{c.name} {{ f_{f.name}.push({rd}); }}")
    inits = ", ".join(f"{rid(f.name)}: f_{f.name}" for f in struct_fields(fields))
    L.append(f"        Ok(Self {{ {inits} }})")
    L.append("    }")
    L.append("}")
    L.append("")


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
    emit_type(msg.name, msg.fields, L)
    L.append(f"impl Message for {msg.name} {{")
    L.append(f"    const OPCODE: u16 = 0x{msg.opcode:04X};")
    L.append(f'    const NAME: &\'static str = "{msg.name}";')
    L.append(f"    const DIRECTION: Direction = Direction::{'C2s' if msg.selector is not None else 'S2c'};")
    L.append("}")
    L.append("")
    return "\n".join(L)


def emit_struct(st):
    L = [f"/// Nested structure {st.name}.", "///"]
    fns = re.match(r"`((?:read|write) FUN_[^`]*)`", st.intro)
    src = f"; {fns.group(1)}" if fns else ""
    L.append(f"/// Spec: `spec/protocol/_STRUCTS.md` (`## {st.name}`){src}.")
    emit_type(st.name, st.fields, L)
    return "\n".join(L)


def emit_union(u):
    """The enum of a union, as the imported unions (`structs.rs`) are written."""
    f, n = u.field, u.name
    vs = f.variants
    L = [f"/// Tagged union `{u.owner}.{f.name}`, selected by `{u.owner}.{f.tag}` (the variant's tag is written in its place).", "///"]
    L.append(f"/// Spec: `spec/protocol/_STRUCTS.md` (`## {u.owner}`).")
    for line in (f.doc or "").splitlines():
        L.append(f"/// {line}" if line else "///")
    L.append("#[derive(Debug, Clone, PartialEq)]")
    L.append(f"pub enum {n} {{")
    for t, v, b in vs:
        L.append(f"    /// Tag {t}.")
        L.append(f"    {v}({b}),")
    L.append("}")
    L.append("")
    L.append(f"impl Default for {n} {{")
    L.append("    fn default() -> Self {")
    L.append(f"        Self::{vs[0][1]}(Default::default())")
    L.append("    }")
    L.append("}")
    L.append("")
    L.append(f"impl {n} {{")
    L.append("    /// Fewest bits of any variant's body (the tag not included).")
    mins = ", ".join(f"<{b} as Wire>::MIN_BITS" for _, _, b in vs)
    L.append(f"    pub const MIN_BITS: usize = crate::min_of(&[{mins}]);")
    L.append("    /// Variant names, in tag order.")
    L.append(f"    pub const NAMES: [&'static str; {len(vs)}] = [{', '.join(chr(34) + v + chr(34) for _, v, _ in vs)}];")
    L.append("    /// The tag of each variant, in the order of [`Self::NAMES`].")
    L.append(f"    pub const TAGS: [u32; {len(vs)}] = [{', '.join(str(t) for t, _, _ in vs)}];")
    L.append("")
    L.append("    /// The tag value of this variant.")
    L.append("    pub fn tag(&self) -> u32 {")
    L.append("        match self {")
    for t, v, _ in vs:
        L.append(f"            Self::{v}(_) => {t},")
    L.append("        }")
    L.append("    }")
    L.append("")
    L.append("    pub fn name(&self) -> &'static str {")
    L.append("        match self {")
    for _, v, _ in vs:
        L.append(f'            Self::{v}(_) => "{v}",')
    L.append("        }")
    L.append("    }")
    L.append("")
    L.append("    /// Encode the selected body (the caller has written the tag).")
    L.append("    pub fn encode_body(&self, w: &mut BitWriter) -> Result<(), EncodeError> {")
    L.append("        match self {")
    for _, v, _ in vs:
        L.append(f"            Self::{v}(b) => b.encode(w),")
    L.append("        }")
    L.append("    }")
    L.append("")
    L.append("    /// Decode the body `tag` selects; a tag with no variant is an error.")
    L.append("    pub fn decode_body(tag: u64, r: &mut BitReader<'_>, field: &'static str) -> Result<Self, DecodeError> {")
    L.append("        Ok(match tag {")
    for t, v, b in vs:
        L.append(f"            {t} => Self::{v}({b}::decode(r)?),")
    L.append("            _ => return Err(DecodeError::BadTag { field, value: tag, bit: r.bit_pos() }),")
    L.append("        })")
    L.append("    }")
    L.append("}")
    L.append("")
    return "\n".join(L)


def emit_union_arb(u, out):
    vs = u.field.variants
    out.append(f"impl Arb for {u.name} {{")
    out.append("    fn arb(g: &mut Gen) -> Self {")
    out.append(f"        match g.pick({len(vs)}) {{")
    for i, (_, v, b) in enumerate(vs):
        pat = str(i) if i + 1 < len(vs) else "_"
        out.append(f"            {pat} => Self::{v}({b}::arb(g)),")
    out.append("        }")
    out.append("    }")
    out.append("}")
    out.append("")


def emit_ext_messages(msgs, has_structs):
    out = [HEADER]
    out.append("//! Messages whose specs were written after the imported codec (`tools/gen_wire.py`).\n")
    out.append("use crate::bits::{BitReader, BitWriter};")
    out.append("use crate::error::{DecodeError, EncodeError};")
    if any(f.kind == "wstring" or (f.elem and f.elem[0] == "wstring") for m in msgs for f in m.fields):
        out.append("use crate::wstring::WString;")
    out.append("use crate::{Direction, Message, Wire};")
    out.append("#[allow(unused_imports)]")
    out.append("use super::structs::*;")
    if has_structs:
        out.append("#[allow(unused_imports)]")
        out.append("use super::ext_structs::*;")
    out.append("")
    for m in msgs:
        out.append(emit_message(m))
    return "\n".join(out).rstrip("\n") + "\n"


def emit_ext_structs(structs):
    out = [HEADER]
    out.append("//! Nested structures from `spec/protocol/_STRUCTS.md` that `structs.rs` lacks, for the")
    out.append("//! messages of `ext_messages.rs` (`tools/gen_wire.py`).\n")
    out.append("use crate::bits::{BitReader, BitWriter};")
    out.append("use crate::error::{DecodeError, EncodeError};")
    if any(f.kind == "wstring" or (f.elem and f.elem[0] == "wstring") for s in structs for f in s.fields):
        out.append("use crate::wstring::WString;")
    out.append("use crate::Wire;")
    out.append("#[allow(unused_imports)]")
    out.append("use super::structs::*;")
    out.append("")
    for s in structs:
        out.append(emit_union(s) if isinstance(s, ExtUnion) else emit_struct(s))
    return "\n".join(out).rstrip("\n") + "\n"


def emit_arb_impl(name, fields, out):
    out.append(f"impl Arb for {name} {{")
    out.append("    fn arb(g: &mut Gen) -> Self {")
    if not fields:
        out.append("        let _ = g;")
    for f in fields:
        if f.kind == "uint":
            cast = "" if f.rust == "u64" else f" as {f.rust}"
            out.append(f"        let f_{f.name} = g.uint({f.bits}){cast};")
        elif f.kind == "int":
            out.append(f"        let f_{f.name} = g.int({f.bits}) as {f.rust};")
        elif f.kind == "bool":
            out.append(f"        let f_{f.name} = g.bool();")
        elif f.kind == "f32":
            out.append(f"        let f_{f.name} = g.f32();")
        elif f.kind == "struct":
            out.append(f"        let f_{f.name} = {f.rust}::arb(g);")
        elif f.kind == "wstring":
            out.append(f"        let f_{f.name} = g.wstring();")
        elif f.kind == "bytes":
            out.append(f"        let f_{f.name} = g.byte_array::<{f.n}>();")
        elif f.kind == "array":
            out.append(f"        let f_{f.name} = core::array::from_fn(|_| {arb_elem(f.elem)});")
        elif f.kind == "union":
            out.append(f"        let f_{f.name} = {f.rust}::arb(g);")
        elif f.kind == "count":
            out.append(f"        let n_{f.name} = g.len({f.bits});")
        else:
            k, eb, et = f.elem
            gen = {"struct": f"{et}::arb(g)", "f32": "g.f32()", "uint": f"g.uint({eb})" + ("" if et == "u64" else f" as {et}"), "int": f"g.int({eb}) as {et}"}[k]
            if f.inline:
                out.append(f"        let n_{f.count.name} = g.len({f.count.bits});")
            out.append(f"        let f_{f.name} = (0..n_{f.count.name}).map(|_| {gen}).collect();")
    inits = ", ".join(f"{rid(f.name)}: f_{f.name}" for f in struct_fields(fields))
    out.append(f"        Self {{ {inits} }}")
    out.append("    }")
    out.append("}")
    out.append("")


def emit_ext_arb(msgs, structs):
    out = [HEADER]
    out.append("use crate::testutil::{Arb, Gen};")
    out.append("use super::ext_messages::*;")
    if structs:
        out.append("use super::ext_structs::*;")
    out.append("#[allow(unused_imports)]")
    out.append("use super::structs::*;")
    out.append("")
    for s in structs:
        if isinstance(s, ExtUnion):
            emit_union_arb(s, out)
        else:
            emit_arb_impl(s.name, s.fields, out)
    for m in msgs:
        emit_arb_impl(m.name, m.fields, out)
    return "\n".join(out).rstrip("\n") + "\n"


def snake(name):
    return re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower()


def emit_ext_tests(msgs, structs):
    out = [HEADER]
    if structs:
        out.append("use crate::testutil::{roundtrip, roundtrip_value, Arb};")
        out.append("use super::ext_messages::*;")
        out.append("use super::ext_structs::*;")
    else:
        out.append("use crate::testutil::roundtrip;")
        out.append("use super::ext_messages::*;")
    out.append("")
    for s in structs:
        if isinstance(s, ExtUnion):
            continue
        out.append("#[test]")
        out.append(f"fn roundtrip_struct_{snake(s.name)}() {{")
        out.append(f"    roundtrip_value({s.name}::arb, None, |_: &{s.name}| 0, 0);")
        out.append("}")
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
            route = ("S2c", "None", "0x03DC", "true", "true" if m.client_sends else "false")
        else:
            route = ("C2s", f"Some({m.selector})", "0x038C", "false", "true")
        states = "ConnState::RealmSelect, ConnState::CharacterSelect, ConnState::World" if m.account else "ConnState::World"
        if m.opcode == 0x0763:
            states = "ConnState::Login, " + states
        routes[m.opcode] = (
            f'    Route {{ opcode: 0x{m.opcode:04X}, name: "{m.name}", direction: Direction::{route[0]}, scope: Scope::Session, '
            f"selector: {route[1]}, states: &[{states}], carriers: &[{route[2]}], next_state: None, "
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
pub mod ext_structs;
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


def spec_message_names():
    """The name of every message spec, generated or not: no generated struct may take one."""
    out = set()
    for fn in os.listdir(SPEC):
        m = re.match(r"(0x[0-9A-F]{4})-(\w+)\.md$", fn)
        if m:
            out.add(m.group(2))
            try:
                out.add(front_matter(read(os.path.join(SPEC, fn))).get("name", m.group(2)))
            except Skip:
                pass
    return out


def emit_imported_tests(text, superseded):
    """The imported `tests.rs` with the superseded messages' round trips left codec-only (`AnyMessage` no longer
    holds them)."""
    for name in superseded:
        text = text.replace(f"    roundtrip::<{name}>();\n", f"    roundtrip_codec::<{name}>();\n")
    use = "use crate::testutil::{Arb, roundtrip, roundtrip_value};"
    if superseded and use in text:
        text = text.replace(use, "use crate::testutil::{Arb, roundtrip, roundtrip_codec, roundtrip_value};")
    return text


def main():
    check = "--check" in sys.argv
    imported_all = imported_messages()
    imported = [(n, op) for n, op in imported_all if op not in SUPERSEDED]
    structs = Structs(struct_names(), spec_message_names() | {n for n, _ in imported_all})
    msgs, skipped = load_ext(imported, structs, index_rows())
    ext_structs = structs.used(msgs)
    changed = []

    names = [n for n, _ in imported] + [m.name for m in msgs]
    write(os.path.join(GEN, "any.rs"), emit_any(names, bool(msgs)), check, changed)
    router = os.path.join(GEN, "router.rs")
    write(router, emit_router(read(router), msgs), check, changed)
    write(os.path.join(GEN, "ext_messages.rs"), emit_ext_messages(msgs, bool(ext_structs)), check, changed)
    write(os.path.join(GEN, "ext_structs.rs"), emit_ext_structs(ext_structs), check, changed)
    write(os.path.join(GEN, "ext_arb.rs"), emit_ext_arb(msgs, ext_structs), check, changed)
    write(os.path.join(GEN, "ext_tests.rs"), emit_ext_tests(msgs, ext_structs), check, changed)
    write(os.path.join(GEN, "mod.rs"), emit_mod(), check, changed)
    tests = os.path.join(GEN, "tests.rs")
    superseded = [n for n, op in imported_all if op in SUPERSEDED]
    write(tests, emit_imported_tests(read(tests), superseded), check, changed)

    print(f"{len(msgs)} extension message(s); {len(skipped)} spec(s) without a codec skipped")
    print(f"{len(ext_structs)} extension struct(s) and union(s)")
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
