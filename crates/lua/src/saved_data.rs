//! Addon saved data (`OnSave` / `OnRestore`): the save levels, where each level's file goes under the user's
//! `AddonSaveData` folder, and the XML the tables are written as. No I/O: the client reads and writes the files.
//!
//! **Files.** The path builder `FUN_1404240b0` (its legacy twin `FUN_140423060` is the restore fallback) makes
//! `%APPDATA%\NCSOFT\WildStar\AddonSaveData\` and then, by level:
//!
//! | level (`CodeEnumAddonSaveLevel`) | folder | suffix |
//! |---|---|---|
//! | General (1) | none | `_Gen` |
//! | Account (2) | [`account_folder`] | `_Acct` |
//! | Realm (3) | account folder, then the realm name | `_Rlm` |
//! | Character (4) | realm folder, then [`character_folder`] | `_Char` |
//!
//! and the file `<stem><suffix>.xml`, where the stem is [`file_stem`]: the toc `Name` and the index of the
//! `Apollo.RegisterAddon` call within the addon (`FUN_140137c20`, `"%s_%d"`). A level whose names are not known yet
//! (no account, realm or character) has no path, and is neither saved nor restored.
//!
//! **Format.** `FUN_14012e780` writes a `<Document>` holding one `<N>` per `lua_next` pair (`FUN_14012e140`):
//! a string key as `K`, a number key as `F`, other keys skipped; the value's type `T` is `b` (`V` is `+` or `-`),
//! `n`, `s` or `t` (a table, its pairs nested); other values (functions, userdata) are skipped. Numbers are written
//! `%.0f` when whole, else `%.13f` with the trailing zeros cut (`FUN_14012ce60`). `FUN_14012e920` reads them back.

use mlua::{Lua, Table, Value};

/// `GameLib.CodeEnumAddonSaveLevel`. `OnSave` / `OnRestore` receive the value; the path builder takes it less one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SaveLevel {
    General = 1,
    Account = 2,
    Realm = 3,
    Character = 4,
}

impl SaveLevel {
    /// The order the client saves and restores them in (`FUN_140135120`, `FUN_140134e60`: levels 0..3).
    pub const ALL: [SaveLevel; 4] = [SaveLevel::General, SaveLevel::Account, SaveLevel::Realm, SaveLevel::Character];

    /// The file name suffix (`FUN_1404240b0`'s `{_Gen, _Acct, _Rlm, _Char}`).
    pub fn suffix(self) -> &'static str {
        match self {
            SaveLevel::General => "_Gen",
            SaveLevel::Account => "_Acct",
            SaveLevel::Realm => "_Rlm",
            SaveLevel::Character => "_Char",
        }
    }
}

/// The names the save paths are built from: who is logged in, where, and as whom. `None` until known.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SaveIdentity {
    /// The login account name and 0x03DB's `realm_token` (`DAT_140c635f0 + 0x1670` and `+ 0x1668`).
    pub account: Option<(String, u32)>,
    /// 0x03DB's `realm_name` (`DAT_140c635f0 + 0x1678`).
    pub realm: Option<String>,
    /// The character's name and 0x07DD's `character_id` (`world + 0x88`, `DAT_140c635f0 + 0x16a0`).
    pub character: Option<(String, u64)>,
}

impl SaveIdentity {
    /// The folders under `AddonSaveData` that hold `level`'s files, outermost first; `None` while a name the level
    /// needs is missing (`FUN_1404240b0` returns an empty path then).
    pub fn folders(&self, level: SaveLevel) -> Option<Vec<String>> {
        self.folders_with(level, character_folder)
    }

    /// The folders of the client's earlier layout, which restore falls back to when a file is not in
    /// [`folders`](Self::folders) (`FUN_140185b10` calls `FUN_140423060`): the character folder is the name alone.
    pub fn legacy_folders(&self, level: SaveLevel) -> Option<Vec<String>> {
        self.folders_with(level, |name, _| name.to_owned())
    }

    fn folders_with(&self, level: SaveLevel, character: impl Fn(&str, u64) -> String) -> Option<Vec<String>> {
        let mut out = Vec::new();
        if level >= SaveLevel::Account {
            let (name, token) = self.account.as_ref().filter(|(n, _)| !n.is_empty())?;
            out.push(account_folder(name, *token));
        }
        if level >= SaveLevel::Realm {
            out.push(self.realm.clone().filter(|r| !r.is_empty())?);
        }
        if level >= SaveLevel::Character {
            // FUN_1404240b0 builds the character folder only for a nonzero id (`DAT_140c635f0 + 0x16a0`).
            let (name, id) = self.character.as_ref().filter(|(n, id)| !n.is_empty() && *id != 0)?;
            out.push(character(name, *id));
        }
        Some(out)
    }
}

/// `"%s_%d"` of the addon's toc name and the number of `Apollo.RegisterAddon` calls it made before this one
/// (`FUN_140137c20`): `Inventory_0`, `Inventory_1`, ...
pub fn file_stem(addon_name: &str, registration: usize) -> String {
    format!("{addon_name}_{registration}")
}

/// `<stem><suffix>.xml`.
pub fn file_name(stem: &str, level: SaveLevel) -> String {
    format!("{stem}{}.xml", level.suffix())
}

/// The account's folder (`FUN_1404240b0`): the account name up to its `@` but at most 3 characters (the whole name
/// when it has no `@`), then the realm token as 8 letters ([`encode_id`]). `1@test.com` with token 1 is `1dbbbbbbb`.
pub fn account_folder(account: &str, realm_token: u32) -> String {
    let chars: Vec<char> = account.chars().collect();
    let keep = match chars.iter().position(|&c| c == '@') {
        Some(at) => at.min(3),
        None => chars.len(),
    };
    let mut out: String = chars[..keep].iter().collect();
    out.push_str(&encode_id(&format!("{realm_token:08x}")));
    out
}

/// The character's folder (`FUN_1404240b0`): `<name>_` and the character id as 16 letters ([`encode_id`]).
pub fn character_folder(name: &str, character_id: u64) -> String {
    format!("{name}_{}", encode_id(&format!("{character_id:016x}")))
}

/// The client's scramble of an id's lowercase hex digits (8 or 16 of them) into folder letters (`FUN_1404240b0`):
/// each half of 8 digits `c0..c7` is reordered to `c7 c0 c2 c1 c6 c3 c5 c4`, except that when `c7` (the first
/// half's last digit) is `0` both halves swap their `c6` and `c7`; then each digit goes through [`id_letter`].
pub fn encode_id(hex: &str) -> String {
    let d: Vec<char> = hex.chars().collect();
    let swap = d.get(7) == Some(&'0');
    let mut out = String::with_capacity(d.len());
    for half in d.chunks(8) {
        if half.len() < 8 {
            out.extend(half.iter().map(|&c| id_letter(c)));
            continue;
        }
        let (first, fifth) = if swap { (half[6], half[7]) } else { (half[7], half[6]) };
        for c in [first, half[0], half[2], half[1], fifth, half[3], half[5], half[4]] {
            out.push(id_letter(c));
        }
    }
    out
}

/// `FUN_140011b20`: `0-9` become `bdfcbajlq7`, `a-f` (either case) `123456`, anything else `X`.
pub fn id_letter(c: char) -> char {
    const DIGITS: [char; 10] = ['b', 'd', 'f', 'c', 'b', 'a', 'j', 'l', 'q', '7'];
    const HEX: [char; 6] = ['1', '2', '3', '4', '5', '6'];
    match c {
        '0'..='9' => DIGITS[c as usize - '0' as usize],
        'a'..='f' => HEX[c as usize - 'a' as usize],
        'A'..='F' => HEX[c as usize - 'A' as usize],
        _ => 'X',
    }
}

/// How deep tables nest before the writer stops descending. The client stops when the Lua stack would pass 8000
/// slots (`FUN_14012e140`'s `0x1f41` check), two per level. **PROVISIONAL**: the slots its caller already holds are
/// not counted, so the cut-off may be a level or two off.
const MAX_DEPTH: usize = 3998;

/// Writes `table` as the client's saved-data XML (`FUN_14012e780`).
pub fn table_to_xml(table: &Table) -> String {
    let mut body = String::new();
    write_pairs(table, 1, &mut body);
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    if body.is_empty() {
        out.push_str("<Document/>\n");
    } else {
        out.push_str("<Document>\n");
        out.push_str(&body);
        out.push_str("</Document>\n");
    }
    out
}

fn write_pairs(table: &Table, depth: usize, out: &mut String) {
    if depth > MAX_DEPTH {
        return;
    }
    for pair in table.pairs::<Value, Value>() {
        let Ok((key, value)) = pair else { continue };
        let key_attr = match &key {
            Value::String(s) => format!("K=\"{}\"", escape(&s.to_string_lossy())),
            Value::Integer(i) => format!("F=\"{}\"", format_number(*i as f64)),
            Value::Number(n) => format!("F=\"{}\"", format_number(*n)),
            _ => continue,
        };
        let indent = "    ".repeat(depth);
        let (kind, text) = match &value {
            Value::Boolean(b) => ("b", if *b { "+" } else { "-" }.to_owned()),
            Value::Integer(i) => ("n", format_number(*i as f64)),
            Value::Number(n) => ("n", format_number(*n)),
            Value::String(s) => ("s", escape(&s.to_string_lossy())),
            Value::Table(t) => {
                let mut children = String::new();
                write_pairs(t, depth + 1, &mut children);
                if children.is_empty() {
                    out.push_str(&format!("{indent}<N {key_attr} T=\"t\"/>\n"));
                } else {
                    out.push_str(&format!("{indent}<N {key_attr} T=\"t\">\n{children}{indent}</N>\n"));
                }
                continue;
            }
            _ => continue,
        };
        out.push_str(&format!("{indent}<N {key_attr} T=\"{kind}\" V=\"{text}\"/>\n"));
    }
}

/// `%.0f` for a whole number, else `%.13f` without its trailing zeros (`FUN_14012e140`, `FUN_14012ce60`).
pub fn format_number(n: f64) -> String {
    if n.is_finite() && n.fract() == 0.0 {
        format!("{n:.0}")
    } else if n.is_finite() {
        let s = format!("{n:.13}");
        s.trim_end_matches('0').to_owned()
    } else {
        // MSVC's printf spelling; the client writes whatever `%.0f` gives.
        if n.is_nan() { "nan".to_owned() } else if n > 0.0 { "inf".to_owned() } else { "-inf".to_owned() }
    }
}

/// XML attribute escaping. The real files show `&quot;` and `&apos;`. **PROVISIONAL**: line breaks and tabs are
/// written as character references so they survive attribute-value normalisation; the client's writer
/// (`FUN_1401a7f50`) was not traced for them.
fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\n' => out.push_str("&#10;"),
            '\r' => out.push_str("&#13;"),
            '\t' => out.push_str("&#9;"),
            c => out.push(c),
        }
    }
    out
}

/// Reads saved-data XML into a new table (`FUN_14012efe0` / `FUN_14012e920`). Each `<N>` under the root sets one
/// pair: the key is `F` as a number when present, else `K` (an empty string when that is missing too); `T` `s`
/// gives `V` (or `""`), `n` gives `V` as a number (the node is skipped without `V`), `b` gives `V == "+"`, `t` a
/// table of the node's own `<N>` children; any other `T` skips the node.
pub fn xml_to_table(lua: &Lua, xml: &str) -> mlua::Result<Table> {
    let text = xml.trim_start_matches('\u{feff}');
    let doc = roxmltree::Document::parse(text).map_err(mlua::Error::external)?;
    let table = lua.create_table()?;
    read_nodes(lua, doc.root_element(), &table, 1)?;
    Ok(table)
}

fn read_nodes(lua: &Lua, parent: roxmltree::Node, table: &Table, depth: usize) -> mlua::Result<()> {
    if depth > MAX_DEPTH {
        return Ok(());
    }
    for node in parent.children().filter(|n| n.has_tag_name("N")) {
        let key = match node.attribute("F").filter(|f| !f.is_empty()) {
            Some(f) => Value::Number(parse_number(f)),
            None => Value::String(lua.create_string(node.attribute("K").unwrap_or(""))?),
        };
        let value = match node.attribute("T") {
            Some("s") => Value::String(lua.create_string(node.attribute("V").unwrap_or(""))?),
            Some("n") => match node.attribute("V") {
                Some(v) => Value::Number(parse_number(v)),
                None => continue,
            },
            Some("b") => match node.attribute("V") {
                Some(v) => Value::Boolean(v == "+"),
                None => continue,
            },
            Some("t") => {
                let child = lua.create_table()?;
                read_nodes(lua, node, &child, depth + 1)?;
                Value::Table(child)
            }
            _ => continue,
        };
        table.set(key, value)?;
    }
    Ok(())
}

/// `FUN_1407dfe80` (a `wcstod`): the longest leading number, `0` when there is none.
fn parse_number(s: &str) -> f64 {
    let s = s.trim_start();
    let mut end = 0;
    for i in (1..=s.len()).rev() {
        if s.is_char_boundary(i) && s[..i].parse::<f64>().is_ok() {
            end = i;
            break;
        }
    }
    s[..end].parse().unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_names_match_the_client() {
        // Folders the real client wrote: account 1@test.com with realm token 1, characters 5 and 6.
        assert_eq!(account_folder("1@test.com", 1), "1dbbbbbbb");
        assert_eq!(account_folder("1@test.com", 2), "1fbbbbbbb");
        assert_eq!(account_folder("resinger", 0), "resingerbbbbbbbb");
        assert_eq!(character_folder("Aurin Female", 5), "Aurin Female_bbbbbbbbbbbbabbb");
        assert_eq!(character_folder("Aurin Male", 6), "Aurin Male_bbbbbbbbbbbbjbbb");
        // At most three characters before the `@`; the hex letters a-f map to digits.
        assert_eq!(account_folder("someone@example.com", 0x10e), "som5bbbbbdb");
    }

    #[test]
    fn id_scramble_swaps_when_the_eighth_digit_is_zero() {
        // c7 != '0': c7 c0 c2 c1 c6 c3 c5 c4.
        assert_eq!(encode_id("01234567"), "lbfdjcab");
        // c7 == '0': c6 and c7 trade places, in both halves.
        assert_eq!(encode_id("0123456001234567"), "jbfdbcabjbfdlcab");
    }

    #[test]
    fn identity_paths_need_their_names() {
        let mut id = SaveIdentity::default();
        assert_eq!(id.folders(SaveLevel::General), Some(vec![]));
        assert_eq!(id.folders(SaveLevel::Account), None);
        id.account = Some(("1@test.com".into(), 1));
        id.realm = Some("OpenStar".into());
        assert_eq!(id.folders(SaveLevel::Realm), Some(vec!["1dbbbbbbb".into(), "OpenStar".into()]));
        assert_eq!(id.folders(SaveLevel::Character), None);
        id.character = Some(("Aurin Female".into(), 5));
        assert_eq!(
            id.folders(SaveLevel::Character).unwrap().last().map(String::as_str),
            Some("Aurin Female_bbbbbbbbbbbbabbb")
        );
        assert_eq!(id.legacy_folders(SaveLevel::Character).unwrap().last().map(String::as_str), Some("Aurin Female"));
        assert_eq!(file_name(&file_stem("Inventory", 1), SaveLevel::Account), "Inventory_1_Acct.xml");
    }

    #[test]
    fn numbers_are_written_as_the_client_does() {
        assert_eq!(format_number(0.0), "0");
        assert_eq!(format_number(-310.0), "-310");
        assert_eq!(format_number(0.5), "0.5");
        assert_eq!(format_number(0.1), "0.1");
        assert_eq!(format_number(1.0 / 3.0), "0.3333333333333");
    }

    #[test]
    fn reads_a_real_file_and_writes_it_back() {
        // BezgelorFieldKit_0_Acct.xml as the real client wrote it.
        let xml = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Document>\n    <N K=\"tErrors\" T=\"t\"/>\n    <N K=\"tLocation\" T=\"t\">\n        <N K=\"nOffsets\" T=\"t\">\n            <N F=\"1\" T=\"n\" V=\"-310\"/>\n            <N F=\"2\" T=\"n\" V=\"0.5\"/>\n        </N>\n    </N>\n    <N K=\"strHotkey\" T=\"s\" V=\"F\"/>\n    <N K=\"bOn\" T=\"b\" V=\"+\"/>\n    <N K=\"bOff\" T=\"b\" V=\"-\"/>\n</Document>\n";
        let lua = Lua::new();
        let t = xml_to_table(&lua, xml).unwrap();
        let offsets: Table = t.get::<Table>("tLocation").unwrap().get("nOffsets").unwrap();
        assert_eq!(offsets.get::<f64>(1).unwrap(), -310.0);
        assert_eq!(offsets.get::<f64>(2).unwrap(), 0.5);
        assert_eq!(t.get::<String>("strHotkey").unwrap(), "F");
        assert!(t.get::<bool>("bOn").unwrap());
        assert!(!t.get::<bool>("bOff").unwrap());
        assert_eq!(t.get::<Table>("tErrors").unwrap().raw_len(), 0);

        // Written back and read again, the same values.
        let again = xml_to_table(&lua, &table_to_xml(&t)).unwrap();
        let offsets: Table = again.get::<Table>("tLocation").unwrap().get("nOffsets").unwrap();
        assert_eq!(offsets.get::<f64>(1).unwrap(), -310.0);
        assert_eq!(again.get::<String>("strHotkey").unwrap(), "F");
        assert!(!again.get::<bool>("bOff").unwrap());
    }

    #[test]
    fn writes_the_client_layout() {
        let lua = Lua::new();
        let t: Table = lua.load("return { nVersion = 1 }").eval().unwrap();
        assert_eq!(
            table_to_xml(&t),
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Document>\n    <N K=\"nVersion\" T=\"n\" V=\"1\"/>\n</Document>\n"
        );
        assert_eq!(
            table_to_xml(&lua.create_table().unwrap()),
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Document/>\n"
        );
        // Functions are skipped, quotes escaped, line breaks kept.
        let t: Table = lua.load("return { f = print, s = 'a \"b\"\\nc' }").eval().unwrap();
        let xml = table_to_xml(&t);
        assert!(!xml.contains("K=\"f\""));
        let back = xml_to_table(&lua, &xml).unwrap();
        assert_eq!(back.get::<String>("s").unwrap(), "a \"b\"\nc");
    }

    #[test]
    fn reader_takes_number_prefixes_and_skips_unknown_types() {
        let lua = Lua::new();
        let t = xml_to_table(
            &lua,
            "<Document><N K=\"a\" T=\"n\" V=\"12abc\"/><N K=\"b\" T=\"x\" V=\"1\"/><N K=\"c\" T=\"n\"/></Document>",
        )
        .unwrap();
        assert_eq!(t.get::<f64>("a").unwrap(), 12.0);
        assert!(t.get::<Value>("b").unwrap().is_nil());
        assert!(t.get::<Value>("c").unwrap().is_nil());
    }
}
