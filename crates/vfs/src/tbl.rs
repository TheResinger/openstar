//! Reader for WildStar's game-data tables (`.tbl`, a format the client calls
//! **DTBL**). Each table is a typed, columnar record set with an optional id →
//! record lookup. The static game data (creatures, items, character options…)
//! lives in these tables under `ClientData://DB/`.
//!
//! Only reading is supported, and only the field types the client actually uses:
//! 32-bit unsigned ints, floats, booleans, 64-bit unsigned ints and UTF-16
//! strings. The on-disk layout (header offsets, 8-byte field alignment, the
//! string heap keyed off the record block) matches the shipping client.

/// Errors produced while parsing a `.tbl` file.
#[derive(Debug, thiserror::Error)]
pub enum TblError {
    #[error("too short to be a DTBL file ({0} bytes)")]
    TooShort(usize),
    #[error("not a DTBL table (bad signature)")]
    BadSignature,
    #[error("{0}")]
    Malformed(String),
}

type Result<T> = std::result::Result<T, TblError>;

/// `DTBL` signature as a little-endian `u32` (the file's first four bytes).
const SIGNATURE: u32 = 0x4454_424C;
const HEADER_SIZE: usize = 96;
const FIELD_DESC_SIZE: usize = 24;
/// Lookup slot meaning "no record for this id".
const NO_LOOKUP: u32 = 0xFFFF_FFFF;

// Header field offsets (all `u64`).
const HDR_NAME_LENGTH: usize = 0x08;
const HDR_NAME_OFFSET: usize = 0x10;
const HDR_RECORD_SIZE: usize = 0x18;
const HDR_FIELD_COUNT: usize = 0x20;
const HDR_FIELD_OFFSET: usize = 0x28;
const HDR_RECORD_COUNT: usize = 0x30;
const HDR_TOTAL_DATA: usize = 0x38;
const HDR_RECORD_OFFSET: usize = 0x40;
const HDR_LOOKUP_COUNT: usize = 0x48;
const HDR_LOOKUP_OFFSET: usize = 0x50;

// Field-descriptor offsets.
const FD_NAME_LENGTH: usize = 0x00;
const FD_NAME_OFFSET: usize = 0x08;
const FD_TYPE: usize = 0x10;

/// A table column's value type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldType {
    /// 32-bit unsigned integer (4 bytes).
    UInt,
    /// 32-bit IEEE float (4 bytes).
    Single,
    /// 32-bit boolean, non-zero = true (4 bytes).
    Boolean,
    /// 64-bit unsigned integer (8 bytes, 8-byte aligned).
    ULong,
    /// UTF-16 string: an 8-byte offset into the string heap (8-byte aligned).
    String,
    /// An unrecognised type; read as a 4-byte `UInt`.
    Other(u16),
}

impl FieldType {
    fn from_raw(raw: u16) -> FieldType {
        match raw {
            3 => FieldType::UInt,
            4 => FieldType::Single,
            11 => FieldType::Boolean,
            20 => FieldType::ULong,
            130 => FieldType::String,
            other => FieldType::Other(other),
        }
    }

    /// The field's width in a record, in bytes.
    fn size(self) -> usize {
        match self {
            FieldType::ULong | FieldType::String => 8,
            _ => 4,
        }
    }
}

/// A column: its name, type, and byte offset within a record.
#[derive(Debug, Clone)]
pub struct FieldDesc {
    pub name: String,
    pub field_type: FieldType,
    pub offset: usize,
    pub size: usize,
}

/// A parsed game table. Holds the whole file and offers typed column access by
/// record index (dense, `0..record_count`) or by id (via the lookup table).
pub struct Tbl {
    data: Vec<u8>,
    name: String,
    record_start: usize,
    record_size: usize,
    record_count: usize,
    lookup_start: usize,
    lookup_count: usize,
    fields: Vec<FieldDesc>,
}

impl Tbl {
    /// Parse a `.tbl` file. Validates the signature and that the field, record,
    /// and lookup regions lie within the data.
    pub fn parse(data: &[u8]) -> Result<Tbl> {
        if data.len() < HEADER_SIZE {
            return Err(TblError::TooShort(data.len()));
        }
        if u32_at(data, 0)? != SIGNATURE {
            return Err(TblError::BadSignature);
        }

        let name_length = u64_at(data, HDR_NAME_LENGTH)? as usize;
        let name_offset = u64_at(data, HDR_NAME_OFFSET)? as usize;
        let record_size = u64_at(data, HDR_RECORD_SIZE)? as usize;
        let field_count = u64_at(data, HDR_FIELD_COUNT)? as usize;
        let field_offset = u64_at(data, HDR_FIELD_OFFSET)? as usize;
        let record_count = u64_at(data, HDR_RECORD_COUNT)? as usize;
        let total_data = u64_at(data, HDR_TOTAL_DATA)? as usize;
        let record_offset = u64_at(data, HDR_RECORD_OFFSET)? as usize;
        let lookup_count = u64_at(data, HDR_LOOKUP_COUNT)? as usize;
        let lookup_offset = u64_at(data, HDR_LOOKUP_OFFSET)? as usize;

        if record_size == 0 {
            return Err(TblError::Malformed("tbl: zero record size".into()));
        }

        let field_base = HEADER_SIZE + field_offset;
        let name_base = field_base + align_up(field_count * FIELD_DESC_SIZE, 16);
        if field_base + field_count * FIELD_DESC_SIZE > data.len() {
            return Err(TblError::Malformed(
                "tbl: field descriptors run past the end".into(),
            ));
        }

        let record_start = HEADER_SIZE + record_offset;
        let lookup_start = HEADER_SIZE + lookup_offset;
        if record_start + total_data > data.len() {
            return Err(TblError::Malformed("tbl: record data runs past the end".into()));
        }
        if lookup_count > 0 && lookup_start + lookup_count * 4 > data.len() {
            return Err(TblError::Malformed("tbl: lookup table runs past the end".into()));
        }
        if record_start + record_count * record_size > data.len() {
            return Err(TblError::Malformed("tbl: records run past the end".into()));
        }

        let name = read_wide(data, HEADER_SIZE + name_offset, name_length);

        // Field offsets within a record accumulate in declaration order, with
        // 8-byte types aligned to 8 bytes.
        let mut fields = Vec::with_capacity(field_count);
        let mut offset = 0usize;
        for i in 0..field_count {
            let f = field_base + i * FIELD_DESC_SIZE;
            let fname_len = u32_at(data, f + FD_NAME_LENGTH)? as usize;
            let fname_off = u64_at(data, f + FD_NAME_OFFSET)? as usize;
            let field_type = FieldType::from_raw(u16_at(data, f + FD_TYPE)?);
            let size = field_type.size();
            if size == 8 && offset % 8 != 0 {
                offset += 8 - (offset % 8);
            }
            let name = read_wide(data, name_base + fname_off, fname_len);
            fields.push(FieldDesc {
                name,
                field_type,
                offset,
                size,
            });
            offset += size;
        }

        Ok(Tbl {
            data: data.to_vec(),
            name,
            record_start,
            record_size,
            record_count,
            lookup_start,
            lookup_count,
            fields,
        })
    }

    /// The table's internal name (e.g. `Creature2DisplayInfo`).
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn record_count(&self) -> usize {
        self.record_count
    }

    pub fn fields(&self) -> &[FieldDesc] {
        &self.fields
    }

    /// The index of the field named `name` (case-insensitive), if any.
    pub fn field_index(&self, name: &str) -> Option<usize> {
        self.fields
            .iter()
            .position(|f| f.name.eq_ignore_ascii_case(name))
    }

    /// Map a table id to its dense record index via the lookup table, if present
    /// and the id resolves to a real record.
    pub fn record_for_id(&self, id: u32) -> Option<usize> {
        if (id as usize) >= self.lookup_count {
            return None;
        }
        let index = u32_at(&self.data, self.lookup_start + id as usize * 4).ok()?;
        (index != NO_LOOKUP && (index as usize) < self.record_count).then_some(index as usize)
    }

    /// The raw bytes of record `index`, or empty if out of range.
    fn record(&self, index: usize) -> &[u8] {
        if index >= self.record_count {
            return &[];
        }
        let at = self.record_start + index * self.record_size;
        &self.data[at..at + self.record_size]
    }

    fn field_at<'a>(&self, record: &'a [u8], field: usize) -> Option<&'a [u8]> {
        let f = self.fields.get(field)?;
        record.get(f.offset..f.offset + f.size)
    }

    /// Read a field as a `u32` (0 if out of range). Works for UInt / Boolean.
    pub fn get_uint(&self, record_index: usize, field: usize) -> u32 {
        let record = self.record(record_index);
        self.field_at(record, field)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .unwrap_or(0)
    }

    /// Read a field as a `u64` (0 if out of range).
    pub fn get_ulong(&self, record_index: usize, field: usize) -> u64 {
        let record = self.record(record_index);
        self.field_at(record, field)
            .filter(|b| b.len() >= 8)
            .map(|b| {
                u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
            })
            .unwrap_or(0)
    }

    /// Read a field as an `f32` (0.0 if out of range).
    pub fn get_single(&self, record_index: usize, field: usize) -> f32 {
        f32::from_bits(self.get_uint(record_index, field))
    }

    /// Read a field as a `bool` (non-zero = true).
    pub fn get_bool(&self, record_index: usize, field: usize) -> bool {
        self.get_uint(record_index, field) != 0
    }

    /// Read a `String` field: the stored 8-byte offset points into the string
    /// heap that follows the records; the text is UTF-16, double-null terminated.
    pub fn get_string(&self, record_index: usize, field: usize) -> String {
        let record = self.record(record_index);
        let Some(bytes) = self.field_at(record, field).filter(|b| b.len() >= 8) else {
            return String::new();
        };
        let offset = u64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]) as usize;
        if offset == 0 {
            return String::new();
        }
        let at = self.record_start + offset;
        read_wide_until_nul(&self.data, at)
    }

    /// Render any field of a record as text, by its declared type (debugging aid).
    pub fn display(&self, record_index: usize, field: usize) -> String {
        match self.fields.get(field).map(|f| f.field_type) {
            Some(FieldType::String) => self.get_string(record_index, field),
            Some(FieldType::Single) => format!("{}", self.get_single(record_index, field)),
            Some(FieldType::ULong) => format!("{}", self.get_ulong(record_index, field)),
            Some(_) => format!("{}", self.get_uint(record_index, field)),
            None => String::new(),
        }
    }
}

/// Round `value` up to the next multiple of `to` (a power of two).
fn align_up(value: usize, to: usize) -> usize {
    (value + to - 1) & !(to - 1)
}

fn u16_at(b: &[u8], at: usize) -> Result<u16> {
    b.get(at..at + 2)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
        .ok_or_else(|| TblError::Malformed("tbl: read past end".into()))
}

fn u32_at(b: &[u8], at: usize) -> Result<u32> {
    b.get(at..at + 4)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .ok_or_else(|| TblError::Malformed("tbl: read past end".into()))
}

fn u64_at(b: &[u8], at: usize) -> Result<u64> {
    b.get(at..at + 8)
        .map(|s| u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
        .ok_or_else(|| TblError::Malformed("tbl: read past end".into()))
}

/// Read a UTF-16 string of `chars` code units (the last is the null terminator).
fn read_wide(data: &[u8], at: usize, chars: usize) -> String {
    if chars <= 1 || at + chars * 2 > data.len() {
        return String::new();
    }
    let units: Vec<u16> = (0..chars - 1)
        .map(|i| u16::from_le_bytes([data[at + i * 2], data[at + i * 2 + 1]]))
        .collect();
    String::from_utf16_lossy(&units)
}

/// Read a UTF-16 string from `at` up to (not including) a double-null.
fn read_wide_until_nul(data: &[u8], at: usize) -> String {
    let mut units = Vec::new();
    let mut i = at;
    while i + 1 < data.len() {
        let u = u16::from_le_bytes([data[i], data[i + 1]]);
        if u == 0 {
            break;
        }
        units.push(u);
        i += 2;
    }
    String::from_utf16_lossy(&units)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a minimal valid DTBL with two columns — a `UInt` then a `ULong`
    /// (to exercise 8-byte offset alignment) and a `String` — two records, and
    /// an id→record lookup. Mirrors the shipping layout closely enough to test
    /// every accessor.
    fn synth() -> Vec<u8> {
        // Regions (absolute file offsets).
        const HDR: usize = 96;
        let field_base = HDR; // field_offset = 0
        let name_base = field_base + align_up(3 * FIELD_DESC_SIZE, 16); // 96 + 80 = 176
        let table_name_at = name_base + 16; // after the field-name heap
        let record_start = 256; // record_offset = 160
        let record_size = 24; // u32 @0, u64 @8, string-offset u64 @16
        let string_heap = record_start + 2 * record_size; // 304
        let lookup_start = string_heap + 8; // after one wide string

        let mut b = vec![0u8; lookup_start + 3 * 4];
        let put_u16 = |b: &mut [u8], at: usize, v: u16| b[at..at + 2].copy_from_slice(&v.to_le_bytes());
        let put_u32 = |b: &mut [u8], at: usize, v: u32| b[at..at + 4].copy_from_slice(&v.to_le_bytes());
        let put_u64 = |b: &mut [u8], at: usize, v: u64| b[at..at + 8].copy_from_slice(&v.to_le_bytes());
        let put_wide = |b: &mut [u8], at: usize, s: &str| {
            for (i, c) in s.encode_utf16().enumerate() {
                put_u16(b, at + i * 2, c);
            }
        };

        put_u32(&mut b, 0, SIGNATURE);
        put_u64(&mut b, HDR_NAME_LENGTH, 3); // "Tb\0"
        put_u64(&mut b, HDR_NAME_OFFSET, (table_name_at - HDR) as u64);
        put_u64(&mut b, HDR_RECORD_SIZE, record_size as u64);
        put_u64(&mut b, HDR_FIELD_COUNT, 3);
        put_u64(&mut b, HDR_FIELD_OFFSET, 0);
        put_u64(&mut b, HDR_RECORD_COUNT, 2);
        put_u64(&mut b, HDR_TOTAL_DATA, (lookup_start - record_start) as u64);
        put_u64(&mut b, HDR_RECORD_OFFSET, (record_start - HDR) as u64);
        put_u64(&mut b, HDR_LOOKUP_COUNT, 3);
        put_u64(&mut b, HDR_LOOKUP_OFFSET, (lookup_start - HDR) as u64);

        // Field descriptors: name length (chars, incl. null), name offset, type.
        let fields = [("a\0", 3u16), ("big\0", 20u16), ("s\0", 130u16)];
        let mut name_off = 0usize;
        for (i, (nm, ty)) in fields.iter().enumerate() {
            let f = field_base + i * FIELD_DESC_SIZE;
            put_u32(&mut b, f + FD_NAME_LENGTH, nm.chars().count() as u32);
            put_u64(&mut b, f + FD_NAME_OFFSET, name_off as u64);
            put_u16(&mut b, f + FD_TYPE, *ty);
            put_wide(&mut b, name_base + name_off, nm);
            name_off += nm.chars().count() * 2;
        }
        put_wide(&mut b, table_name_at, "Tb\0");

        // Record 0: a = 42, big = 0x1_0000_0003, s -> "hi".
        put_u32(&mut b, record_start, 42);
        put_u64(&mut b, record_start + 8, 0x1_0000_0003);
        put_u64(&mut b, record_start + 16, (string_heap - record_start) as u64);
        put_wide(&mut b, string_heap, "hi\0");
        // Record 1: a = 7, big = 0, s empty (offset 0).
        put_u32(&mut b, record_start + record_size, 7);

        // Lookup: id 0 -> none, id 1 -> record 0, id 2 -> record 1.
        put_u32(&mut b, lookup_start, NO_LOOKUP);
        put_u32(&mut b, lookup_start + 4, 0);
        put_u32(&mut b, lookup_start + 8, 1);
        b
    }

    #[test]
    fn parses_fields_records_and_lookup() {
        let t = Tbl::parse(&synth()).expect("synthetic table parses");
        assert_eq!(t.name(), "Tb");
        assert_eq!(t.record_count(), 2);
        assert_eq!(t.fields().len(), 3);

        // Field names and the 8-byte alignment: a@0 (u32), big@8 (u64), s@16.
        assert_eq!(t.field_index("a"), Some(0));
        assert_eq!(t.field_index("BIG"), Some(1)); // case-insensitive
        assert_eq!(t.fields()[0].offset, 0);
        assert_eq!(t.fields()[1].offset, 8);
        assert_eq!(t.fields()[2].offset, 16);

        assert_eq!(t.get_uint(0, 0), 42);
        assert_eq!(t.get_ulong(0, 1), 0x1_0000_0003);
        assert_eq!(t.get_string(0, 2), "hi");
        assert_eq!(t.get_uint(1, 0), 7);
        assert_eq!(t.get_string(1, 2), "");
    }

    #[test]
    fn maps_ids_through_the_lookup() {
        let t = Tbl::parse(&synth()).unwrap();
        assert_eq!(t.record_for_id(0), None); // NO_LOOKUP slot
        assert_eq!(t.record_for_id(1), Some(0));
        assert_eq!(t.record_for_id(2), Some(1));
        assert_eq!(t.record_for_id(99), None); // past the lookup table
    }

    #[test]
    fn rejects_bad_signature() {
        let mut b = synth();
        b[0] ^= 0xFF;
        assert!(matches!(Tbl::parse(&b), Err(TblError::BadSignature)));
    }
}
