//! The client `.tbl` container: header, column descriptors, fixed-size records, string heap, id lookup.
//!
//! Derived from the tables themselves (clean-room; see the crate README). Layout, all little endian:
//!
//! ```text
//! 0   "LBTD"  u32 0
//! 8   u64 table-name chars (incl. NUL)      16 u64 0
//! 24  u64 record size      32 u64 column count      40 u64 column table offset (from byte 96)
//! 48  u64 row count        56 u64 record region size (rows + string heap)
//! 64  u64 records offset (from byte 96)     72 u64 lookup count (= max id + 1)
//! 80  u64 lookup offset (from byte 96)      88 u64 0
//! 96  table name, UTF-16, NUL, padded to 16
//!     column table: count x { u64 name chars, u64 name offset (into the name block), u16 type, u16 0, u32 aux }
//!     name block: UTF-16 NUL-terminated names, each padded to 16 (so the block ends 16-aligned)
//!     records (record size each), then the UTF-16 string heap, padded to 16; string cells are u64 byte offsets from the records start
//!     lookup: u32[lookup count], row index of id N or 0xFFFFFFFF; the file is padded to 16
//! ```
//! Record layout: columns in order, 4-byte cells (u32, f32, bool) and 8-byte cells (u64, string offset);
//! 8-byte cells are 8-aligned inside the record; the record is padded to `record size`.

use std::fmt;
use std::path::Path;

pub const HEADER_SIZE: usize = 96;
pub const NO_ROW: u32 = 0xFFFF_FFFF;
const MAGIC: &[u8; 4] = b"LBTD";

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Format(String),
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "io: {e}"),
            Error::Format(s) => write!(f, "tbl: {s}"),
        }
    }
}
impl std::error::Error for Error {}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}
fn bad<T>(s: impl Into<String>) -> Result<T, Error> {
    Err(Error::Format(s.into()))
}

/// Column storage types; the numeric codes are the file's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColType {
    U32 = 3,
    F32 = 4,
    Bool = 11,
    U64 = 20,
    Str = 130,
}
impl ColType {
    pub fn from_code(c: u16) -> Option<ColType> {
        Some(match c {
            3 => ColType::U32,
            4 => ColType::F32,
            11 => ColType::Bool,
            20 => ColType::U64,
            130 => ColType::Str,
            _ => return None,
        })
    }
    pub fn size(self) -> usize {
        match self {
            ColType::U32 | ColType::F32 | ColType::Bool => 4,
            ColType::U64 | ColType::Str => 8,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Column {
    pub name: String,
    pub ty: ColType,
    pub aux: u32,
    /// Byte offset inside a record.
    pub offset: usize,
}

/// A table opened over its file bytes. Rows are read in place.
pub struct Tbl {
    bytes: Vec<u8>,
    pub name: String,
    pub columns: Vec<Column>,
    pub record_size: usize,
    pub row_count: usize,
    records_base: usize,
    pub region_size: usize,
    pub lookup_count: usize,
    lookup_base: usize,
}

fn u64_at(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes(b[o..o + 8].try_into().unwrap())
}
fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
fn utf16(b: &[u8], off: usize, chars_with_nul: usize) -> Result<String, Error> {
    if chars_with_nul == 0 || off + chars_with_nul * 2 > b.len() {
        return bad("name runs past end of file");
    }
    let u: Vec<u16> = b[off..off + (chars_with_nul - 1) * 2]
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    String::from_utf16(&u).map_err(|_| Error::Format("name is not UTF-16".into()))
}
fn align(n: usize, to: usize) -> usize {
    (n + to - 1) / to * to
}

impl Tbl {
    pub fn open(path: impl AsRef<Path>) -> Result<Tbl, Error> {
        Tbl::parse(std::fs::read(path)?)
    }

    pub fn parse(bytes: Vec<u8>) -> Result<Tbl, Error> {
        let b = &bytes[..];
        if b.len() < HEADER_SIZE {
            return bad("shorter than the header");
        }
        if &b[0..4] != MAGIC {
            return bad("bad magic");
        }
        let lim = |v: u64, what: &str| -> Result<usize, Error> {
            if v > u32::MAX as u64 * 4 {
                bad(format!("{what} out of range"))
            } else {
                Ok(v as usize)
            }
        };
        let name_chars = lim(u64_at(b, 8), "name length")?;
        let record_size = lim(u64_at(b, 24), "record size")?;
        let ncols = lim(u64_at(b, 32), "column count")?;
        let cols_off = HEADER_SIZE + lim(u64_at(b, 40), "column offset")?;
        let row_count = lim(u64_at(b, 48), "row count")?;
        let region_size = lim(u64_at(b, 56), "region size")?;
        let records_base = HEADER_SIZE + lim(u64_at(b, 64), "records offset")?;
        let lookup_count = lim(u64_at(b, 72), "lookup count")?;
        let lookup_base = HEADER_SIZE + lim(u64_at(b, 80), "lookup offset")?;
        let name = utf16(b, HEADER_SIZE, name_chars)?;

        let name_block = cols_off + align(ncols * 24, 16);
        if name_block > b.len() {
            return bad("column table runs past end of file");
        }
        let mut columns = Vec::with_capacity(ncols);
        let mut pos = 0usize;
        for i in 0..ncols {
            let e = cols_off + i * 24;
            let nchars = lim(u64_at(b, e), "column name length")?;
            let noff = lim(u64_at(b, e + 8), "column name offset")?;
            let code = u16::from_le_bytes([b[e + 16], b[e + 17]]);
            let aux = u32_at(b, e + 20);
            let ty = match ColType::from_code(code) {
                Some(t) => t,
                None => return bad(format!("{name}: unknown column type {code}")),
            };
            if b[e + 18] != 0 || b[e + 19] != 0 {
                return bad(format!("{name}: nonzero reserved column field"));
            }
            let cname = utf16(b, name_block + noff, nchars)?;
            if ty.size() == 8 && pos % 8 != 0 {
                pos += 4;
            }
            columns.push(Column { name: cname, ty, aux, offset: pos });
            pos += ty.size();
        }
        if pos > record_size {
            return bad(format!("{name}: columns need {pos} bytes, record is {record_size}"));
        }
        if records_base + row_count * record_size > b.len() || records_base + region_size > b.len() {
            return bad(format!("{name}: records run past end of file"));
        }
        if row_count * record_size > region_size {
            return bad(format!("{name}: rows larger than record region"));
        }
        if lookup_base + lookup_count * 4 > b.len() {
            return bad(format!("{name}: lookup runs past end of file"));
        }
        Ok(Tbl { bytes, name, columns, record_size, row_count, records_base, region_size, lookup_count, lookup_base })
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn column_index(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|c| c.name == name)
    }

    fn cell(&self, row: usize, col: usize) -> usize {
        debug_assert!(row < self.row_count);
        self.records_base + row * self.record_size + self.columns[col].offset
    }
    /// Raw 4-byte cell (u32, f32 bits or bool).
    pub fn u32(&self, row: usize, col: usize) -> u32 {
        u32_at(&self.bytes, self.cell(row, col))
    }
    pub fn f32(&self, row: usize, col: usize) -> f32 {
        f32::from_bits(self.u32(row, col))
    }
    pub fn bool(&self, row: usize, col: usize) -> bool {
        self.u32(row, col) != 0
    }
    pub fn u64(&self, row: usize, col: usize) -> u64 {
        u64_at(&self.bytes, self.cell(row, col))
    }
    /// The string a string cell points at.
    pub fn str(&self, row: usize, col: usize) -> String {
        self.str_at(self.u64(row, col) as usize)
    }
    /// The UTF-16 string at a heap offset (from the records start). Out-of-range or unpaired data reads as lossy text.
    pub fn str_at(&self, off: usize) -> String {
        let s = self.records_base + off;
        if s >= self.bytes.len() {
            return String::new();
        }
        let mut u = Vec::new();
        for c in self.bytes[s..].chunks_exact(2) {
            let v = u16::from_le_bytes([c[0], c[1]]);
            if v == 0 {
                break;
            }
            u.push(v);
        }
        String::from_utf16_lossy(&u)
    }

    /// Row index of an id, via the file's lookup array.
    pub fn row_of_id(&self, id: u32) -> Option<usize> {
        if id as usize >= self.lookup_count {
            return None;
        }
        match u32_at(&self.bytes, self.lookup_base + id as usize * 4) {
            NO_ROW => None,
            r if (r as usize) < self.row_count => Some(r as usize),
            _ => None,
        }
    }
    pub fn lookup_raw(&self, id: usize) -> u32 {
        u32_at(&self.bytes, self.lookup_base + id * 4)
    }

    /// Decodes every cell into an owned model (strings resolved). The first column must be the u32 `ID`.
    pub fn decode(&self) -> Model {
        let mut cells = Vec::with_capacity(self.row_count * self.columns.len());
        for r in 0..self.row_count {
            for (c, col) in self.columns.iter().enumerate() {
                cells.push(match col.ty {
                    ColType::U32 | ColType::F32 | ColType::Bool => Cell::W(self.u32(r, c)),
                    ColType::U64 => Cell::Q(self.u64(r, c)),
                    ColType::Str => Cell::S(self.str(r, c)),
                });
            }
        }
        Model {
            name: self.name.clone(),
            columns: self.columns.iter().map(|c| (c.name.clone(), c.ty, c.aux)).collect(),
            record_size: self.record_size,
            cells,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    /// u32 / f32 bits / bool, raw.
    W(u32),
    Q(u64),
    S(String),
}

/// An owned table, enough to write the file back byte for byte.
#[derive(Clone, Debug)]
pub struct Model {
    pub name: String,
    pub columns: Vec<(String, ColType, u32)>,
    pub record_size: usize,
    /// Row-major, `columns.len()` cells per row.
    pub cells: Vec<Cell>,
}

fn push_utf16(out: &mut Vec<u8>, s: &str) {
    for u in s.encode_utf16() {
        out.extend_from_slice(&u.to_le_bytes());
    }
    out.extend_from_slice(&[0, 0]);
}
fn pad16(out: &mut Vec<u8>) {
    while out.len() % 16 != 0 {
        out.push(0);
    }
}

impl Model {
    pub fn row_count(&self) -> usize {
        if self.columns.is_empty() { 0 } else { self.cells.len() / self.columns.len() }
    }

    /// Writes the file. The string heap is rebuilt in first-use order with identical strings shared;
    /// the id lookup is rebuilt from column 0 (the `ID` column).
    pub fn to_bytes(&self) -> Vec<u8> {
        let ncols = self.columns.len();
        let rows = self.row_count();
        // Heap.
        let mut heap: Vec<u8> = Vec::new();
        let mut seen: std::collections::HashMap<&str, u64> = std::collections::HashMap::new();
        let heap_base = rows * self.record_size;
        let mut recs = vec![0u8; heap_base];
        let mut offs = Vec::with_capacity(ncols);
        let mut pos = 0usize;
        for (_, ty, _) in &self.columns {
            if ty.size() == 8 && pos % 8 != 0 {
                pos += 4;
            }
            offs.push(pos);
            pos += ty.size();
        }
        let mut max_id: i64 = -1;
        let mut ids: Vec<u32> = Vec::with_capacity(rows);
        for r in 0..rows {
            for c in 0..ncols {
                let o = r * self.record_size + offs[c];
                match &self.cells[r * ncols + c] {
                    Cell::W(v) => recs[o..o + 4].copy_from_slice(&v.to_le_bytes()),
                    Cell::Q(v) => recs[o..o + 8].copy_from_slice(&v.to_le_bytes()),
                    Cell::S(s) => {
                        let off = *seen.entry(s.as_str()).or_insert_with(|| {
                            let at = (heap_base + heap.len()) as u64;
                            push_utf16(&mut heap, s);
                            at
                        });
                        recs[o..o + 8].copy_from_slice(&off.to_le_bytes());
                    }
                }
            }
            if let Some(Cell::W(id)) = self.cells.get(r * ncols) {
                ids.push(*id);
                max_id = max_id.max(*id as i64);
            }
        }
        let lookup_count = if rows == 0 { 0 } else { (max_id + 1) as usize };
        let mut lookup = vec![NO_ROW; lookup_count];
        for (r, id) in ids.iter().enumerate() {
            lookup[*id as usize] = r as u32;
        }

        let mut name_bytes = Vec::new();
        push_utf16(&mut name_bytes, &self.name);
        let mut names = Vec::new();
        let mut entries = Vec::new();
        for (n, ty, aux) in &self.columns {
            let nchars = n.encode_utf16().count() + 1;
            entries.extend_from_slice(&(nchars as u64).to_le_bytes());
            entries.extend_from_slice(&(names.len() as u64).to_le_bytes());
            entries.extend_from_slice(&(*ty as u16).to_le_bytes());
            entries.extend_from_slice(&0u16.to_le_bytes());
            entries.extend_from_slice(&aux.to_le_bytes());
            push_utf16(&mut names, n);
            pad16(&mut names);
        }
        let mut out = vec![0u8; HEADER_SIZE];
        out.extend_from_slice(&name_bytes);
        pad16(&mut out);
        let cols_off = out.len() - HEADER_SIZE;
        out.extend_from_slice(&entries);
        pad16(&mut out);
        out.extend_from_slice(&names);
        pad16(&mut out);
        let rec_off = out.len() - HEADER_SIZE;
        let region = recs.len() + heap.len();
        out.extend_from_slice(&recs);
        out.extend_from_slice(&heap);
        pad16(&mut out);
        let lk_off = out.len() - HEADER_SIZE;
        for v in &lookup {
            out.extend_from_slice(&v.to_le_bytes());
        }
        pad16(&mut out);
        out[0..4].copy_from_slice(MAGIC);
        let h = |o: usize, v: u64, out: &mut Vec<u8>| out[o..o + 8].copy_from_slice(&v.to_le_bytes());
        h(8, (self.name.encode_utf16().count() + 1) as u64, &mut out);
        h(24, self.record_size as u64, &mut out);
        h(32, ncols as u64, &mut out);
        h(40, cols_off as u64, &mut out);
        h(48, rows as u64, &mut out);
        h(56, region as u64, &mut out);
        // an empty table stores both offsets as 0
        let (rec_off, lk_off) = if rows == 0 { (0, 0) } else { (rec_off, lk_off) };
        h(64, rec_off as u64, &mut out);
        h(72, lookup_count as u64, &mut out);
        h(80, lk_off as u64, &mut out);
        out
    }
}
