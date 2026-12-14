//! Emits one typed reader module per table from the table's own header. Used by `build.rs`.
//! Column names are the client's own, converted to snake_case; nothing here knows any table by name.

use crate::format::{ColType, Tbl};
use std::collections::HashSet;
use std::fmt::Write;

const KEYWORDS: &[&str] = &[
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let",
    "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait",
    "true", "type", "unsafe", "use", "where", "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final",
    "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "gen",
];

/// `WorldLocation2` -> `world_location2`, `ID` -> `id`, `localizedTextIdName` -> `localized_text_id_name`,
/// `HTTPServer` -> `http_server`.
pub fn snake(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut out = String::new();
    for (i, &ch) in c.iter().enumerate() {
        if ch.is_ascii_uppercase() {
            let prev_lower = i > 0 && (c[i - 1].is_ascii_lowercase() || c[i - 1].is_ascii_digit());
            let acronym_end = i > 0 && c[i - 1].is_ascii_uppercase() && c.get(i + 1).is_some_and(|n| n.is_ascii_lowercase());
            if (prev_lower || acronym_end) && !out.ends_with('_') {
                out.push('_');
            }
            out.push(ch.to_ascii_lowercase());
        } else if ch.is_ascii_alphanumeric() {
            out.push(ch);
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    let mut out = out.trim_matches('_').to_string();
    if out.is_empty() || out.starts_with(|ch: char| ch.is_ascii_digit()) {
        out.insert_str(0, "c_");
    }
    if KEYWORDS.contains(&out.as_str()) {
        out.push('_');
    }
    out
}

fn type_name(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_alphanumeric()).collect()
}

/// Rust code for one table (a `pub mod`).
pub fn table_module(t: &Tbl) -> String {
    let mut o = String::new();
    let m = snake(&t.name);
    let _ = writeln!(o, "/// Table `{}`: {} columns.", t.name, t.columns.len());
    let _ = writeln!(o, "pub mod {m} {{");
    let _ = writeln!(o, "    use crate::format::{{Error, Tbl}};");
    let _ = writeln!(o, "    pub const NAME: &str = {:?};", t.name);
    let _ = writeln!(o, "    /// Column names and type codes as the header declares them; checked when a table is opened.");
    let _ = writeln!(o, "    pub const COLUMNS: &[(&str, u16)] = &[");
    for c in &t.columns {
        let _ = writeln!(o, "        ({:?}, {}),", c.name, c.ty as u16);
    }
    let _ = writeln!(o, "    ];");
    let _ = writeln!(o, "    /// True when `t` has exactly the schema this module was generated from.");
    let _ = writeln!(o, "    pub fn matches(t: &Tbl) -> bool {{");
    let _ = writeln!(o, "        t.name == NAME && t.columns.len() == COLUMNS.len()");
    let _ = writeln!(o, "            && t.columns.iter().zip(COLUMNS).all(|(c, (n, k))| c.name == *n && c.ty as u16 == *k)");
    let _ = writeln!(o, "    }}");
    let _ = writeln!(o, "    pub struct Table(Tbl);");
    let _ = writeln!(o, "    impl Table {{");
    let _ = writeln!(o, "        /// Fails if the file's schema differs from the one this code was generated from.");
    let _ = writeln!(o, "        pub fn from_tbl(t: Tbl) -> Result<Self, Error> {{");
    let _ = writeln!(o, "            if matches(&t) {{ Ok(Table(t)) }} else {{ Err(Error::Format(format!(\"{{}}: schema differs from generated code\", t.name))) }}");
    let _ = writeln!(o, "        }}");
    let _ = writeln!(o, "        pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self, Error> {{ Self::from_tbl(Tbl::open(path)?) }}");
    let _ = writeln!(o, "        pub fn tbl(&self) -> &Tbl {{ &self.0 }}");
    let _ = writeln!(o, "        pub fn len(&self) -> usize {{ self.0.row_count }}");
    let _ = writeln!(o, "        pub fn is_empty(&self) -> bool {{ self.0.row_count == 0 }}");
    let _ = writeln!(o, "        pub fn get(&self, id: u32) -> Option<Row<'_>> {{ self.0.row_of_id(id).map(|row| Row {{ t: &self.0, row }}) }}");
    let _ = writeln!(o, "        pub fn row(&self, index: usize) -> Option<Row<'_>> {{ (index < self.0.row_count).then(|| Row {{ t: &self.0, row: index }}) }}");
    let _ = writeln!(o, "        pub fn iter(&self) -> impl Iterator<Item = Row<'_>> + '_ {{ (0..self.0.row_count).map(|row| Row {{ t: &self.0, row }}) }}");
    let _ = writeln!(o, "    }}");
    let _ = writeln!(o, "    /// One row, read in place.");
    let _ = writeln!(o, "    #[derive(Clone, Copy)]");
    let _ = writeln!(o, "    pub struct Row<'a> {{ t: &'a Tbl, row: usize }}");
    let _ = writeln!(o, "    impl<'a> Row<'a> {{");
    let _ = writeln!(o, "        pub fn index(&self) -> usize {{ self.row }}");
    let mut used: HashSet<String> = ["index"].iter().map(|s| s.to_string()).collect();
    for (i, c) in t.columns.iter().enumerate() {
        let mut n = snake(&c.name);
        let base = n.clone();
        let mut k = 2;
        while !used.insert(n.clone()) {
            n = format!("{base}_{k}");
            k += 1;
        }
        let (ret, call) = match c.ty {
            ColType::U32 => ("u32", "u32"),
            ColType::F32 => ("f32", "f32"),
            ColType::Bool => ("bool", "bool"),
            ColType::U64 => ("u64", "u64"),
            ColType::Str => ("String", "str"),
        };
        let _ = writeln!(o, "        /// `{}`", c.name);
        let _ = writeln!(o, "        pub fn {n}(&self) -> {ret} {{ self.t.{call}(self.row, {i}) }}");
    }
    let _ = writeln!(o, "    }}");
    let _ = writeln!(o, "}}");
    let _ = type_name; // reserved for a per-table row type name if wanted
    o
}

/// All modules plus `pub fn open_all`-style registry: a list of (header name, column count) for tooling.
pub fn all(tables: &[Tbl]) -> String {
    let mut s = String::from("// @generated from the client tables' headers. Do not edit; not committed.\n");
    let mut seen = HashSet::new();
    let mut reg = String::from("/// Does `t` match the generated schema for its header name? None when no module exists for that name.\npub fn schema_matches(t: &crate::format::Tbl) -> Option<bool> {\n    match t.name.as_str() {\n");
    for t in tables {
        if seen.insert(snake(&t.name)) {
            s.push_str(&table_module(t));
            let _ = writeln!(reg, "        {:?} => Some({}::matches(t)),", t.name, snake(&t.name));
        }
    }
    reg.push_str("        _ => None,\n    }\n}\n");
    s.push_str(&reg);
    s
}
