//! Reads the constants a WildStar Lua library registration function sets, by emulating its machine code over an
//! abstract Lua stack. Usage: luaregs <WildStar64.exe> <hexaddr>[=Name] ...  -> JSON on stdout.

use std::collections::HashMap;

use iced_x86::{ConditionCode, Decoder, DecoderOptions, Instruction, Mnemonic, OpKind, Register};
use serde_json::{json, Map, Value as J};

struct Pe {
    data: Vec<u8>,
    base: u64,
    secs: Vec<(u64, u64, u64, u64)>, // va, vsize, raw ptr, raw size
}

impl Pe {
    fn load(path: &str) -> Pe {
        let data = std::fs::read(path).unwrap();
        let e = u32::from_le_bytes(data[0x3c..0x40].try_into().unwrap()) as usize;
        let nsec = u16::from_le_bytes(data[e + 6..e + 8].try_into().unwrap()) as usize;
        let optsz = u16::from_le_bytes(data[e + 20..e + 22].try_into().unwrap()) as usize;
        let opt = e + 24;
        let base = u64::from_le_bytes(data[opt + 24..opt + 32].try_into().unwrap());
        let mut secs = Vec::new();
        for i in 0..nsec {
            let s = opt + optsz + i * 40;
            let r = |o: usize| u32::from_le_bytes(data[s + o..s + o + 4].try_into().unwrap()) as u64;
            secs.push((base + r(12), r(8), r(20), r(16)));
        }
        Pe { data, base, secs }
    }
    fn byte(&self, va: u64) -> Option<u8> {
        for &(v, vs, rp, rs) in &self.secs {
            if va >= v && va < v + vs.max(rs) {
                let o = va - v;
                return Some(if o < rs { self.data[(rp + o) as usize] } else { 0 });
            }
        }
        None
    }
    fn read(&self, va: u64, n: usize) -> Option<u64> {
        let mut x = 0u64;
        for i in 0..n {
            x |= (self.byte(va + i as u64)? as u64) << (8 * i);
        }
        Some(x)
    }
    fn bytes(&self, va: u64, n: usize) -> Vec<u8> {
        (0..n).map_while(|i| self.byte(va + i as u64)).collect()
    }
    fn cstr(&self, va: u64) -> Option<String> {
        let mut v = Vec::new();
        for i in 0..512 {
            let b = self.byte(va + i)?;
            if b == 0 {
                break;
            }
            v.push(b);
        }
        // A wide string reads as one char here: try UTF-16.
        if v.len() <= 1 && self.byte(va + 1) == Some(0) && self.byte(va) != Some(0) {
            let mut w = Vec::new();
            for i in 0..256 {
                let c = self.read(va + 2 * i, 2)? as u16;
                if c == 0 {
                    break;
                }
                w.push(c);
            }
            return String::from_utf16(&w).ok();
        }
        String::from_utf8(v).ok()
    }
}

#[derive(Clone, Debug, PartialEq)]
enum V {
    U,
    I(u64),
    L,
    Stack(i64),
    Frame(i64),
    Key(String),
    Tab(usize),
    Fun(u64),
}

#[derive(Clone, Debug)]
enum Out {
    Num(f64),
    Str(String),
    Tab(usize),
    Fun(u64),
    Bool(bool),
    /// `GF<id>+<offset>:<int|float>`: a field of a GameFormula.tbl row.
    Formula(String),
    Unknown(String),
}

#[derive(Default, Debug)]
struct Tab {
    name: String,
    lib: bool,
    fields: Vec<(String, Out)>,
    funcs: Vec<(String, u64)>,
}

#[derive(Clone, Copy)]
struct Flags {
    a: Option<u64>,
    b: Option<u64>,
    bits: u32,
    test: bool,
}

struct Emu<'a> {
    pe: &'a Pe,
    regs: HashMap<Register, V>,
    xmm: HashMap<Register, (V, V)>,
    lua: HashMap<i64, V>,
    frame: HashMap<i64, V>,
    top: i64,
    flags: Option<Flags>,
    tabs: Vec<Tab>,
    notes: Vec<String>,
    inline: usize,
    l_in_rdx: bool,
    gf_null: bool,
}

const TOP_OFF: i64 = 0x10;

const LUA_HELPERS: &[u64] = &[0x140058710, 0x1400f06f0, 0x1400eff50, 0x14005ea50, 0x1400f0490, 0x140058a40, 0x140057020];

/// Whether the function at `va` calls one of the Lua stack helpers in its first bytes: a sub-function that registers
/// constants, worth emulating in place.
fn calls_lua_helpers(pe: &Pe, va: u64) -> bool {
    let code = pe.bytes(va, 0x3000);
    let mut dec = Decoder::with_ip(64, &code, va, DecoderOptions::NONE);
    while dec.can_decode() {
        let ins = dec.decode();
        if ins.mnemonic() == Mnemonic::Call && ins.op_kind(0) == OpKind::NearBranch64 && LUA_HELPERS.contains(&ins.near_branch_target()) {
            return true;
        }
        if ins.mnemonic() == Mnemonic::Int3 {
            break;
        }
    }
    false
}

fn full(r: Register) -> Register {
    r.full_register()
}

impl<'a> Emu<'a> {
    fn new(pe: &'a Pe) -> Self {
        let mut e = Emu {
            pe,
            regs: HashMap::new(),
            xmm: HashMap::new(),
            lua: HashMap::new(),
            frame: HashMap::new(),
            top: 16,
            flags: None,
            tabs: Vec::new(),
            notes: Vec::new(),
            inline: 0,
            l_in_rdx: false,
            gf_null: std::env::var_os("LUAREGS_GF_NULL").is_some(),
        };
        e.regs.insert(Register::RCX, V::L);
        e.regs.insert(Register::RSP, V::Frame(0));
        e
    }

    fn get(&self, r: Register) -> V {
        if r.is_xmm() {
            return self.xmm.get(&r).map(|x| x.0.clone()).unwrap_or(V::U);
        }
        let v = self.regs.get(&full(r)).cloned().unwrap_or(V::U);
        let size = r.size();
        match v {
            V::I(x) if size < 8 => V::I(x & ((1u64 << (size * 8)) - 1)),
            other if size < 8 && size != 4 => {
                let _ = other;
                V::U
            }
            other => other,
        }
    }

    fn set(&mut self, r: Register, v: V) {
        if r.is_xmm() {
            self.xmm.insert(r, (v, V::U));
            return;
        }
        let size = r.size();
        let v = match (size, v) {
            (8, v) => v,
            (4, V::I(x)) => V::I(x & 0xffff_ffff),
            (4, v @ (V::Stack(_) | V::Frame(_) | V::L)) => v,
            (4, V::Key(k)) if k.starts_with("GF") => V::Key(k),
            (4, _) => V::U,
            (s, V::I(x)) => match self.regs.get(&full(r)) {
                Some(V::I(old)) => {
                    let m = (1u64 << (s * 8)) - 1;
                    V::I((old & !m) | (x & m))
                }
                _ => V::U,
            },
            _ => V::U,
        };
        self.regs.insert(full(r), v);
    }

    /// The address a memory operand names, as an abstract pointer.
    fn addr(&self, ins: &Instruction) -> V {
        if ins.is_ip_rel_memory_operand() {
            return V::I(ins.ip_rel_memory_address());
        }
        let disp = ins.memory_displacement64() as i64;
        let base = if ins.memory_base() == Register::None { V::I(0) } else { self.get(ins.memory_base()) };
        let idx = if ins.memory_index() == Register::None {
            Some(0i64)
        } else {
            match self.get(ins.memory_index()) {
                V::I(x) => Some(x as i64 * ins.memory_index_scale() as i64),
                _ => None,
            }
        };
        let Some(idx) = idx else { return V::U };
        match base {
            V::I(x) => V::I((x as i64).wrapping_add(disp).wrapping_add(idx) as u64),
            V::Stack(o) => V::Stack(o + disp + idx),
            V::Frame(o) => V::Frame(o + disp + idx),
            V::L if idx == 0 => V::Key(format!("L+{disp:#x}")), // a field of the lua_State
            V::Key(k) if idx == 0 && k.starts_with("GF") && !k.contains('+') => V::Key(format!("{k}+{disp:#x}")),
            V::Tab(_) | V::Fun(_) => V::U,
            _ => V::U,
        }
    }

    fn load(&self, a: &V, size: usize) -> V {
        match a {
            V::I(0xdead_0010) if self.l_in_rdx => V::L,
            V::I(x) => self.pe.read(*x, size).map(V::I).unwrap_or(V::U),
            V::Stack(o) => mask(self.lua.get(o).cloned().unwrap_or(V::U), size),
            V::Frame(o) => mask(self.frame.get(o).cloned().unwrap_or(V::U), size),
            V::Key(k) if k == &format!("L+{TOP_OFF:#x}") => V::Stack(self.top),
            V::Key(k) if k == "L+0x18" => V::Stack(0),
            V::Key(k) if k.starts_with("GF") && k.contains('+') => V::Key(k.clone()),
            _ => V::U,
        }
    }

    fn store(&mut self, a: &V, v: V, size: usize) {
        let v = mask(v, size);
        match a {
            V::Stack(o) => {
                self.lua.insert(*o, v);
            }
            V::Frame(o) => {
                self.frame.insert(*o, v);
            }
            V::Key(k) if k == &format!("L+{TOP_OFF:#x}") => match v {
                V::Stack(o) => self.top = o,
                other => self.notes.push(format!("top set to {other:?}")),
            },
            _ => {}
        }
    }

    fn operand(&self, ins: &Instruction, i: u32) -> V {
        match ins.op_kind(i) {
            OpKind::Register => self.get(ins.op_register(i)),
            OpKind::Memory => self.load(&self.addr(ins), ins.memory_size().size().max(1)),
            OpKind::Immediate8
            | OpKind::Immediate16
            | OpKind::Immediate32
            | OpKind::Immediate64
            | OpKind::Immediate8to16
            | OpKind::Immediate8to32
            | OpKind::Immediate8to64
            | OpKind::Immediate32to64 => V::I(ins.immediate(i)),
            _ => V::U,
        }
    }

    fn write(&mut self, ins: &Instruction, i: u32, v: V) {
        match ins.op_kind(i) {
            OpKind::Register => self.set(ins.op_register(i), v),
            OpKind::Memory => {
                let a = self.addr(ins);
                self.store(&a, v, ins.memory_size().size().max(1));
            }
            _ => {}
        }
    }

    fn opsize(ins: &Instruction, i: u32) -> u32 {
        match ins.op_kind(i) {
            OpKind::Register => ins.op_register(i).size() as u32,
            OpKind::Memory => ins.memory_size().size() as u32,
            _ => 8,
        }
    }

    fn push_lua(&mut self, v: V, tag: u64) {
        self.lua.insert(self.top, v);
        self.lua.insert(self.top + 8, V::I(tag));
        self.top += 16;
    }

    fn new_tab(&mut self, name: String) -> usize {
        self.tabs.push(Tab { name, ..Default::default() });
        self.tabs.len() - 1
    }

    fn tvalue(&self, o: &V) -> Out {
        let (val, tag) = match o {
            V::Stack(x) => (self.lua.get(x).cloned().unwrap_or(V::U), self.lua.get(&(x + 8)).cloned()),
            V::Frame(x) => (self.frame.get(x).cloned().unwrap_or(V::U), self.frame.get(&(x + 8)).cloned()),
            other => return Out::Unknown(format!("{other:?}")),
        };
        match (tag, val) {
            (Some(V::I(3)), V::I(bits)) => Out::Num(f64::from_bits(bits)),
            (Some(V::I(1)), V::I(b)) => Out::Bool(b & 0xffff_ffff != 0),
            (Some(V::I(3)), V::Key(s)) if s.starts_with("GF") => Out::Formula(s),
            (Some(V::I(4)), V::Key(s)) | (_, V::Key(s)) => Out::Str(s),
            (Some(V::I(5)), V::Tab(t)) | (_, V::Tab(t)) => Out::Tab(t),
            (_, V::Fun(f)) => Out::Fun(f),
            (t, v) => Out::Unknown(format!("tag {t:?} value {v:?}")),
        }
    }

    fn settable(&mut self, t: V, k: V, v: V) {
        let table = match self.tvalue(&t) {
            Out::Tab(id) => id,
            other => {
                self.notes.push(format!("settable on {other:?}"));
                return;
            }
        };
        let key = match self.tvalue(&k) {
            Out::Str(s) => s,
            Out::Num(n) => format!("[{n}]"),
            other => format!("?{other:?}"),
        };
        let val = self.tvalue(&v);
        self.tabs[table].fields.push((key, val));
    }

    fn set_named(&mut self, name: String, value: i64) {
        // `name = value` into the table under the top of the stack (index -1 before the pushes).
        let t = self.top - 16;
        match self.tvalue(&V::Stack(t)) {
            Out::Tab(id) => self.tabs[id].fields.push((name, Out::Num(value as f64))),
            other => self.notes.push(format!("enum set on {other:?}")),
        }
    }

    fn clobber(&mut self) {
        for r in [Register::RAX, Register::RCX, Register::RDX, Register::R8, Register::R9, Register::R10, Register::R11] {
            self.regs.insert(r, V::U);
        }
    }

    fn reg_i(&self, r: Register) -> Option<u64> {
        match self.get(r) {
            V::I(x) => Some(x),
            _ => None,
        }
    }

    fn call(&mut self, target: u64) {
        let rdx = self.get(Register::RDX);
        let r8 = self.get(Register::R8);
        let r9 = self.get(Register::R9);
        let str_at = |e: &Self, v: &V| match v {
            V::I(p) => e.pe.cstr(*p),
            _ => None,
        };
        let mut ret = V::U;
        match target {
            0x140057020 => {
                let name = str_at(self, &rdx).unwrap_or_default();
                let id = self.new_tab(name);
                self.tabs[id].lib = true;
                if let V::I(mut p) = r8 {
                    loop {
                        let (Some(n), Some(f)) = (self.pe.read(p, 8), self.pe.read(p + 8, 8)) else { break };
                        if n == 0 {
                            break;
                        }
                        let name = self.pe.cstr(n).unwrap_or_default();
                        self.tabs[id].funcs.push((name, f));
                        p += 16;
                    }
                }
                self.push_lua(V::Tab(id), 5);
            }
            0x1400569b0 => {
                let name = str_at(self, &rdx).unwrap_or_default();
                let id = self.new_tab(format!("metatable {name}"));
                self.push_lua(V::Tab(id), 5);
                ret = V::I(1);
            }
            0x140062650 => {
                let s = match (&rdx, &r8) {
                    (V::I(p), V::I(n)) => {
                        // A literal holds no NUL: a length past one is a misread loop counter.
                        let b = self.pe.bytes(*p, (*n as usize).min(4096));
                        let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
                        String::from_utf8_lossy(&b[..end]).into_owned()
                    }
                    _ => str_at(self, &rdx).unwrap_or_else(|| "?".into()),
                };
                ret = V::Key(s);
            }
            0x140058710 => {
                let s = match (&rdx, &r8) {
                    (V::I(p), V::I(n)) => {
                        // A literal holds no NUL: a length past one is a misread loop counter.
                        let b = self.pe.bytes(*p, (*n as usize).min(4096));
                        let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
                        String::from_utf8_lossy(&b[..end]).into_owned()
                    }
                    _ => str_at(self, &rdx).unwrap_or_else(|| "?".into()),
                };
                self.push_lua(V::Key(s), 4);
            }
            0x14005c1b0 => {
                let id = self.new_tab(String::new());
                ret = V::Tab(id);
            }
            0x140058900 => {
                let id = self.new_tab(String::new());
                self.push_lua(V::Tab(id), 5);
            }
            0x1400580e0 => {
                let idx = self.reg_i(Register::EDX).map(|x| x as u32 as i32).unwrap_or(0);
                ret = if idx < 0 && idx > -10000 {
                    V::Stack(self.top + 16 * idx as i64)
                } else if idx > 0 {
                    V::Stack(16 * (idx as i64 - 1))
                } else {
                    V::U
                };
            }
            0x14005ea50 => self.settable(rdx, r8, r9),
            0x14005e8e0 => {
                // gettable: a key naming a library already registered fetches that library (`_G[name]`).
                let found = match self.tvalue(&r8) {
                    Out::Str(k) => self.tabs.iter().position(|t| t.lib && t.name == k),
                    _ => None,
                };
                let (v, tag) = match found {
                    Some(id) => (V::Tab(id), V::I(5)),
                    None => (V::U, V::U),
                };
                match r9 {
                    V::Stack(o) => {
                        self.lua.insert(o, v);
                        self.lua.insert(o + 8, tag);
                    }
                    V::Frame(o) => {
                        self.frame.insert(o, v);
                        self.frame.insert(o + 8, tag);
                    }
                    _ => {}
                }
            }
            0x140060ab0 => ret = V::Fun(0),
            0x1400f06f0 | 0x1400eff50 => {
                let name = str_at(self, &r8).unwrap_or_else(|| "?".into());
                let value = self.reg_i(Register::R9D).map(|x| x as u32 as i32 as i64).unwrap_or(i64::MIN);
                self.set_named(name, value);
            }
            0x1400f0490 => {
                let name = str_at(self, &r8).unwrap_or_else(|| "?".into());
                let count = match self.get(Register::RSP) {
                    V::Frame(o) => self.frame.get(&(o + 0x20)).cloned(),
                    _ => None,
                };
                let count = match count {
                    Some(V::I(c)) => c as u32 as usize,
                    _ => {
                        self.notes.push(format!("array {name}: count unknown"));
                        0
                    }
                };
                let id = self.new_tab(name.clone());
                if let V::I(arr) = r9 {
                    for i in 0..count {
                        let p = arr + 16 * i as u64;
                        let n = self.pe.read(p, 8).and_then(|n| self.pe.cstr(n)).unwrap_or_else(|| "?".into());
                        let v = self.pe.read(p + 8, 4).map(|v| v as u32 as i32 as i64).unwrap_or(i64::MIN);
                        self.tabs[id].fields.push((n, Out::Num(v as f64)));
                    }
                }
                let t = self.top - 16;
                match self.tvalue(&V::Stack(t)) {
                    Out::Tab(parent) => self.tabs[parent].fields.push((name, Out::Tab(id))),
                    other => self.notes.push(format!("array set on {other:?}")),
                }
            }
            0x14005e2c0 | 0x1407db4f0 => {}
            0x140058a40 => {
                // lua_setfield(L, idx, k): t[k] = top-1, pop.
                let idx = self.reg_i(Register::EDX).map(|x| x as u32 as i32).unwrap_or(0);
                let t = if idx < 0 { V::Stack(self.top + 16 * idx as i64) } else { V::Stack(16 * (idx as i64 - 1)) };
                let k = str_at(self, &r8).unwrap_or_else(|| "?".into());
                let kslot = -1000; // scratch slot for the key TValue
                self.frame.insert(kslot, V::Key(k));
                self.frame.insert(kslot + 8, V::I(4));
                self.settable(t, V::Frame(kslot), V::Stack(self.top - 16));
                self.top -= 16;
            }
            0x1400f0340 => {
                // GuildResult_<name> = value for 128 {wchar* name, int value} at 0x140c30dd0, on the table at top-1.
                let t = self.top - 16;
                let id = match self.tvalue(&V::Stack(t)) {
                    Out::Tab(id) => Some(id),
                    _ => None,
                };
                for i in 0..0x80u64 {
                    let p = 0x140c30dd0 + 16 * i;
                    let n = self.pe.read(p, 8).and_then(|n| self.pe.cstr(n)).unwrap_or_else(|| "?".into());
                    let v = self.pe.read(p + 8, 4).map(|v| v as u32 as i32 as i64).unwrap_or(i64::MIN);
                    match id {
                        Some(id) => self.tabs[id].fields.push((format!("GuildResult_{n}"), Out::Num(v as f64))),
                        None => {}
                    }
                }
                if id.is_none() {
                    self.notes.push("GuildResult on non-table".into());
                }
            }
            0x140200220 => {
                // The GameFormula.tbl row with this id (null if absent): loads from it name a formula field.
                ret = match self.reg_i(Register::ECX) {
                    _ if self.gf_null => V::I(0),
                    Some(id) => V::Key(format!("GF{}", id as u32)),
                    None => V::U,
                };
            }
            other if self.inline < 3 && calls_lua_helpers(self.pe, other) => {
                let saved = self.regs.clone();
                let rsp = match self.get(Register::RSP) {
                    V::Frame(o) => o,
                    _ => 0,
                };
                self.regs.insert(Register::RSP, V::Frame(rsp - 8));
                self.inline += 1;
                self.run(other);
                self.inline -= 1;
                let ret = self.regs.get(&Register::RAX).cloned().unwrap_or(V::U);
                for r in [Register::RBX, Register::RBP, Register::RDI, Register::RSI, Register::R12, Register::R13, Register::R14, Register::R15, Register::RSP] {
                    match saved.get(&r) {
                        Some(v) => { self.regs.insert(r, v.clone()); }
                        None => { self.regs.remove(&r); }
                    }
                }
                self.clobber();
                self.regs.insert(Register::RAX, ret);
                return;
            }
            other => self.notes.push(format!("call {other:#x}")),
        }
        self.clobber();
        self.regs.insert(Register::RAX, ret);
    }

    fn cond(&self, cc: ConditionCode) -> Option<bool> {
        let f = self.flags?;
        let (a, b) = (f.a?, f.b?);
        let m = if f.bits >= 64 { u64::MAX } else { (1u64 << f.bits) - 1 };
        let (a, b) = (a & m, b & m);
        let sx = |x: u64| -> i64 {
            let s = 64 - f.bits.min(64);
            ((x << s) as i64) >> s
        };
        let r = if f.test { a & b } else { a.wrapping_sub(b) & m };
        let zf = r == 0;
        let sf = sx(r) < 0;
        let (cf, lt) = if f.test { (false, sf) } else { (a < b, sx(a) < sx(b)) };
        Some(match cc {
            ConditionCode::e => zf,
            ConditionCode::ne => !zf,
            ConditionCode::b => cf,
            ConditionCode::ae => !cf,
            ConditionCode::be => cf || zf,
            ConditionCode::a => !cf && !zf,
            ConditionCode::l => lt,
            ConditionCode::ge => !lt,
            ConditionCode::le => lt || zf,
            ConditionCode::g => !lt && !zf,
            ConditionCode::s => sf,
            ConditionCode::ns => !sf,
            _ => return None,
        })
    }

    fn arith_flags(&mut self, r: Option<u64>, bits: u32) {
        self.flags = Some(Flags { a: r, b: Some(0), bits, test: false });
    }

    fn run(&mut self, start: u64) {
        let mut ip = start;
        let mut steps = 0;
        let mut depth = 0usize;
        while steps < 200_000 {
            steps += 1;
            let code = self.pe.bytes(ip, 16);
            let mut dec = Decoder::with_ip(64, &code, ip, DecoderOptions::NONE);
            let ins = dec.decode();
            if ins.is_invalid() {
                self.notes.push(format!("invalid instruction at {ip:#x}"));
                return;
            }
            let next = ins.next_ip();
            ip = next;
            if std::env::var_os("LUAREGS_TRACE").is_some() {
                eprintln!("{:#x} {} | rax={:?} xmm0={:?}", ins.ip(), ins, self.get(Register::RAX), self.xmm.get(&Register::XMM0));
            }
            match ins.mnemonic() {
                Mnemonic::Mov | Mnemonic::Movsd | Mnemonic::Movq | Mnemonic::Movss | Mnemonic::Movd => {
                    if ins.op_count() == 2 {
                        let v = self.operand(&ins, 1);
                        self.write(&ins, 0, v);
                    }
                }
                Mnemonic::Movups | Mnemonic::Movaps | Mnemonic::Movdqu | Mnemonic::Movdqa => {
                    // 16 bytes: a whole TValue.
                    match (ins.op_kind(0), ins.op_kind(1)) {
                        (OpKind::Register, OpKind::Memory) => {
                            let a = self.addr(&ins);
                            let lo = self.load(&a, 8);
                            let hi = match &a {
                                V::Stack(o) => self.load(&V::Stack(o + 8), 8),
                                V::Frame(o) => self.load(&V::Frame(o + 8), 8),
                                V::I(x) => self.load(&V::I(x + 8), 8),
                                _ => V::U,
                            };
                            self.xmm.insert(ins.op_register(0), (lo, hi));
                        }
                        (OpKind::Memory, OpKind::Register) => {
                            let a = self.addr(&ins);
                            let (lo, hi) = self.xmm.get(&ins.op_register(1)).cloned().unwrap_or((V::U, V::U));
                            self.store(&a, lo, 8);
                            match a {
                                V::Stack(o) => self.store(&V::Stack(o + 8), hi, 8),
                                V::Frame(o) => self.store(&V::Frame(o + 8), hi, 8),
                                _ => {}
                            }
                        }
                        (OpKind::Register, OpKind::Register) => {
                            let v = self.xmm.get(&ins.op_register(1)).cloned().unwrap_or((V::U, V::U));
                            self.xmm.insert(ins.op_register(0), v);
                        }
                        _ => {}
                    }
                }
                Mnemonic::Movzx => {
                    let v = self.operand(&ins, 1);
                    self.write(&ins, 0, v);
                }
                Mnemonic::Movsx | Mnemonic::Movsxd => {
                    let v = match self.operand(&ins, 1) {
                        V::I(x) => {
                            let s = Self::opsize(&ins, 1) * 8;
                            V::I(((((x << (64 - s)) as i64) >> (64 - s)) as u64) & u64::MAX)
                        }
                        _ => V::U,
                    };
                    self.write(&ins, 0, v);
                }
                Mnemonic::Lea => {
                    let a = self.addr(&ins);
                    let a = match a {
                        V::Key(_) => V::U,
                        other => other,
                    };
                    self.set(ins.op_register(0), a);
                }
                Mnemonic::Add | Mnemonic::Sub => {
                    let a = self.operand(&ins, 0);
                    let b = self.operand(&ins, 1);
                    let neg = ins.mnemonic() == Mnemonic::Sub;
                    let bits = Self::opsize(&ins, 0) * 8;
                    let r = match (&a, &b) {
                        (V::I(x), V::I(y)) => V::I(if neg { x.wrapping_sub(*y) } else { x.wrapping_add(*y) }),
                        (V::Stack(o), V::I(y)) => V::Stack(if neg { o - *y as i64 } else { o + *y as i64 }),
                        (V::Frame(o), V::I(y)) => V::Frame(if neg { o - *y as i64 } else { o + *y as i64 }),
                        _ => V::U,
                    };
                    if neg {
                        self.flags = Some(Flags {
                            a: match a { V::I(x) => Some(x), _ => None },
                            b: match b { V::I(x) => Some(x), _ => None },
                            bits,
                            test: false,
                        });
                    } else {
                        self.arith_flags(match &r { V::I(x) => Some(*x), _ => None }, bits);
                    }
                    self.write(&ins, 0, r);
                }
                Mnemonic::Inc | Mnemonic::Dec => {
                    let a = self.operand(&ins, 0);
                    let bits = Self::opsize(&ins, 0) * 8;
                    let r = match a {
                        V::I(x) => V::I(if ins.mnemonic() == Mnemonic::Dec { x.wrapping_sub(1) } else { x.wrapping_add(1) }),
                        _ => V::U,
                    };
                    self.arith_flags(match &r { V::I(x) => Some(*x), _ => None }, bits);
                    self.write(&ins, 0, r);
                }
                Mnemonic::Cmp | Mnemonic::Test => {
                    let a = self.operand(&ins, 0);
                    let b = self.operand(&ins, 1);
                    self.flags = Some(Flags {
                        a: match a { V::I(x) => Some(x), _ => None },
                        b: match b { V::I(x) => Some(x), _ => None },
                        bits: Self::opsize(&ins, 0) * 8,
                        test: ins.mnemonic() == Mnemonic::Test,
                    });
                }
                Mnemonic::Xor | Mnemonic::Xorps | Mnemonic::Pxor | Mnemonic::Xorpd => {
                    let same = ins.op_count() == 2
                        && ins.op_kind(0) == OpKind::Register
                        && ins.op_kind(1) == OpKind::Register
                        && ins.op_register(0) == ins.op_register(1);
                    if same {
                        if ins.op_register(0).is_xmm() {
                            self.xmm.insert(ins.op_register(0), (V::I(0), V::I(0)));
                        } else {
                            self.set(ins.op_register(0), V::I(0));
                        }
                        self.arith_flags(Some(0), 64);
                    } else {
                        let r = match (self.operand(&ins, 0), self.operand(&ins, 1)) {
                            (V::I(x), V::I(y)) => V::I(x ^ y),
                            _ => V::U,
                        };
                        self.write(&ins, 0, r);
                    }
                }
                Mnemonic::Or | Mnemonic::And | Mnemonic::Shl | Mnemonic::Shr | Mnemonic::Sar | Mnemonic::Imul => {
                    let (a, b) = if ins.op_count() >= 2 {
                        (self.operand(&ins, if ins.op_count() == 3 { 1 } else { 0 }), self.operand(&ins, if ins.op_count() == 3 { 2 } else { 1 }))
                    } else {
                        (V::U, V::U)
                    };
                    let bits = Self::opsize(&ins, 0) * 8;
                    let r = match (a, b) {
                        (V::I(x), V::I(y)) => V::I(match ins.mnemonic() {
                            Mnemonic::Or => x | y,
                            Mnemonic::And => x & y,
                            Mnemonic::Shl => x << (y & 63),
                            Mnemonic::Shr => x >> (y & 63),
                            Mnemonic::Sar => ((x as i64) >> (y & 63)) as u64,
                            _ => x.wrapping_mul(y),
                        }),
                        (_, V::I(y)) if ins.mnemonic() == Mnemonic::Or && (y as i64) == -1 => V::I(u64::MAX),
                        (_, V::I(0)) if ins.mnemonic() == Mnemonic::And => V::I(0),
                        _ => V::U,
                    };
                    self.arith_flags(match &r { V::I(x) => Some(*x), _ => None }, bits);
                    self.write(&ins, 0, r);
                }
                Mnemonic::Cvtsi2sd => {
                    let v = match self.operand(&ins, 1) {
                        V::I(x) => {
                            let s = Self::opsize(&ins, 1) * 8;
                            let n = ((x << (64 - s)) as i64) >> (64 - s);
                            V::I((n as f64).to_bits())
                        }
                        V::Key(k) if k.starts_with("GF") => V::Key(format!("{k}:int")),
                        _ => V::U,
                    };
                    self.xmm.insert(ins.op_register(0), (v, V::U));
                }
                Mnemonic::Cvtdq2pd | Mnemonic::Cvtps2pd => {
                    let int = ins.mnemonic() == Mnemonic::Cvtdq2pd;
                    let src = if ins.op_kind(1) == OpKind::Register {
                        self.xmm.get(&ins.op_register(1)).map(|x| x.0.clone()).unwrap_or(V::U)
                    } else {
                        self.operand(&ins, 1)
                    };
                    let v = match src {
                        V::I(x) if int => V::I(((x as u32 as i32) as f64).to_bits()),
                        V::I(x) => V::I((f32::from_bits(x as u32) as f64).to_bits()),
                        V::Key(k) if k.starts_with("GF") => V::Key(format!("{k}:{}", if int { "int" } else { "float" })),
                        _ => V::U,
                    };
                    self.xmm.insert(ins.op_register(0), (v, V::U));
                }
                Mnemonic::Cvtss2sd => {
                    let v = match self.operand(&ins, 1) {
                        V::I(x) => V::I((f32::from_bits(x as u32) as f64).to_bits()),
                        V::Key(k) if k.starts_with("GF") => V::Key(format!("{k}:float")),
                        _ => V::U,
                    };
                    self.xmm.insert(ins.op_register(0), (v, V::U));
                }
                Mnemonic::Push => {
                    let v = self.operand(&ins, 0);
                    if let V::Frame(o) = self.get(Register::RSP) {
                        self.frame.insert(o - 8, v);
                        self.regs.insert(Register::RSP, V::Frame(o - 8));
                    }
                }
                Mnemonic::Pop => {
                    if let V::Frame(o) = self.get(Register::RSP) {
                        let v = self.frame.get(&o).cloned().unwrap_or(V::U);
                        self.write(&ins, 0, v);
                        self.regs.insert(Register::RSP, V::Frame(o + 8));
                    }
                }
                Mnemonic::Call => {
                    if ins.op_kind(0) == OpKind::NearBranch64 {
                        self.call(ins.near_branch_target());
                    } else {
                        // A table's row count or row (`DAT_140c63838` / a table vfunc): 0 / null, so loops over a
                        // table's rows run zero times and the static constants after them are still read.
                        self.notes.push(format!("indirect call at {:#x}", ins.ip()));
                        self.clobber();
                        self.regs.insert(Register::RAX, V::I(0));
                    }
                }
                Mnemonic::Jmp => {
                    if ins.op_kind(0) == OpKind::NearBranch64 {
                        let t = ins.near_branch_target();
                        // A tail call out of the function.
                        if t < start || t > start + 0x10000 {
                            self.call(t);
                            if depth == 0 {
                                return;
                            }
                        } else {
                            ip = t;
                        }
                    } else {
                        self.notes.push(format!("indirect jmp at {:#x}", ins.ip()));
                        return;
                    }
                }
                Mnemonic::Ret => {
                    if depth == 0 {
                        return;
                    }
                    depth -= 1;
                }
                Mnemonic::Nop | Mnemonic::Int3 => {}
                _ if ins.flow_control() == iced_x86::FlowControl::ConditionalBranch => {
                    let t = ins.near_branch_target();
                    match self.cond(ins.condition_code()) {
                        Some(true) => ip = t,
                        Some(false) => {}
                        None => {
                            // Unknown (GC checks, inline index2adr): take the fall-through, unless it is a backward
                            // branch, which would loop on an unknown condition.
                        }
                    }
                }
                _ => {
                    if ins.op_count() > 0 && ins.op_kind(0) == OpKind::Register {
                        let r = ins.op_register(0);
                        if r.is_xmm() {
                            self.xmm.insert(r, (V::U, V::U));
                        } else if r != Register::RSP {
                            self.set(r, V::U);
                        }
                    }
                }
            }
            if ins.mnemonic() == Mnemonic::Mov && ins.op_count() == 2 && ins.op_kind(0) == OpKind::Register && ins.op_register(0) == Register::RBP {
                // frame pointer set up from RSP: fine, values are Frame-relative.
            }
        }
        self.notes.push("step limit".into());
        let _ = &mut depth;
    }
}

fn mask(v: V, size: usize) -> V {
    match v {
        V::I(x) if size < 8 => V::I(x & ((1u64 << (size * 8)) - 1)),
        other => other,
    }
}

fn out_json(tabs: &[Tab], v: &Out, depth: usize) -> J {
    match v {
        Out::Num(n) => {
            if n.fract() == 0.0 && n.abs() < 1e15 {
                json!(*n as i64)
            } else {
                json!(n)
            }
        }
        Out::Str(s) => json!({"str": s}),
        Out::Bool(b) => json!(b),
        Out::Formula(f) => {
            let (id, rest) = f[2..].split_once('+').unwrap_or((&f[2..], ""));
            let (off, ty) = rest.split_once(':').unwrap_or((rest, "?"));
            json!({"formula": id.parse::<u32>().unwrap_or(0), "offset": off, "type": ty})
        }
        Out::Fun(f) => json!({"fn": format!("{f:#x}")}),
        Out::Tab(id) if depth < 4 => tab_json(tabs, *id, depth + 1),
        Out::Tab(id) => json!({"tab": id}),
        Out::Unknown(s) => json!({"unknown": s}),
    }
}

fn tab_json(tabs: &[Tab], id: usize, depth: usize) -> J {
    let t = &tabs[id];
    let mut m = Map::new();
    for (k, v) in &t.fields {
        if matches!(v, Out::Fun(_)) {
            continue;
        }
        if m.contains_key(k) {
            m.insert(format!("{k}#dup"), out_json(tabs, v, depth));
        } else {
            m.insert(k.clone(), out_json(tabs, v, depth));
        }
    }
    J::Object(m)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let pe = Pe::load(&args[1]);
    let _ = pe.base;
    let mut all = Map::new();
    for a in &args[2..] {
        let (addr, label) = match a.split_once('=') {
            Some((x, l)) => (x, l.to_string()),
            None => (a.as_str(), a.clone()),
        };
        let addr = u64::from_str_radix(addr.trim_start_matches("0x"), 16).unwrap();
        let (label, l_in_rdx) = match label.strip_suffix(":rdx") {
            Some(l) => (l.to_string(), true),
            None => (label, false),
        };
        let mut e = Emu::new(&pe);
        if l_in_rdx {
            // The opener takes (owner, ctx) with the lua_State at ctx+0x10.
            e.l_in_rdx = true;
            e.regs.insert(Register::RCX, V::U);
            e.regs.insert(Register::RDX, V::I(0xdead_0000));
        }
        e.run(addr);
        let mut libs = Map::new();
        for (i, t) in e.tabs.iter().enumerate() {
            if !t.lib {
                continue;
            }
            let mut lib = Map::new();
            lib.insert("constants".into(), tab_json(&e.tabs, i, 0));
            lib.insert(
                "functions".into(),
                J::Array(t.funcs.iter().map(|(n, f)| json!([n, format!("{f:#x}")])).collect()),
            );
            libs.insert(t.name.clone(), J::Object(lib));
        }
        let mut entry = Map::new();
        entry.insert("addr".into(), json!(format!("{addr:#x}")));
        entry.insert("libs".into(), J::Object(libs));
        let mut notes = e.notes.clone();
        notes.dedup();
        entry.insert("notes".into(), json!(notes));
        all.insert(label, J::Object(entry));
    }
    println!("{}", serde_json::to_string_pretty(&J::Object(all)).unwrap());
}
