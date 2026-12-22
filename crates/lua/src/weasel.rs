//! The client's text formatter (its English one, vtable `0x140b564f0`), which fills `$1n`, `$c(XP)`, `$?f/a/b;` and
//! `$(spell=38779.cd)` into a text: `String_GetWeaselString` and the texts the client shows
//! (`spec/rules/text-formatter.md`).
//!
//! `FUN_1400b7d60` is the entry, `FUN_1400c12b0` the main loop, `FUN_1400c1980` the codes after an argument,
//! `FUN_1400b7780` a `$(...)`, `FUN_1400b86f0` a `$?...;` and `FUN_1400b8980` the insertion of a text.

use mlua::{Lua, ObjectLike, Value};

/// The sex of an argument that is neither male (0) nor female (1).
const SEX_NONE: usize = 2;

/// One argument of a text.
#[derive(Debug, Clone)]
pub struct Arg {
    /// The names `$x(name)` finds it by (`FUN_1400b67e0` adds one: the player in a quest text is both `target` and
    /// `player`); its position ("1", "2", ...) finds it too.
    pub keys: Vec<String>,
    pub name: Option<String>,
    pub props: Vec<(String, String)>,
    pub count: i32,
    pub float: f32,
    pub sex: usize,
    pub faction: u32,
    /// A `{ strLiteral = ... }` table (`FUN_14050d3a0` -> `FUN_1404ddb40`): its name is inserted as it is, neither
    /// formatted nor stripped of its `{...}` notes (`FUN_1400b8980`, slot 1 of the argument's vtable).
    pub literal: bool,
}

impl Default for Arg {
    fn default() -> Arg {
        Arg { keys: Vec::new(), name: None, props: Vec::new(), count: 1, float: 0.0, sex: SEX_NONE, faction: 0, literal: false }
    }
}

impl Arg {
    /// A text: it names itself and counts 1.
    pub fn text(s: impl Into<String>) -> Arg {
        Arg { name: Some(s.into()), ..Arg::default() }
    }

    /// A number: it has no name, so `$1n` prints nothing of it.
    pub fn number(v: f64) -> Arg {
        Arg { count: v as i32, float: v as f32, ..Arg::default() }
    }

    /// A text our own code passes, which also counts when it is a number.
    fn either(s: &str) -> Arg {
        let mut a = Arg::text(s);
        if let Ok(v) = s.parse::<f64>() {
            (a.count, a.float) = (v as i32, v as f32);
        }
        a
    }

    fn prop(&self, name: &str) -> Option<&str> {
        let own = self.props.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str());
        own.or_else(|| self.name.as_deref().filter(|_| name.eq_ignore_ascii_case("name")))
    }
}

/// What a text's `$(spell=...)`-like tokens and player conditions read of the game.
pub trait Tokens {
    /// The text of `kind=id` (`kind` without the `=`, in lower case), with the property after the dot for the kinds
    /// that take one. `None` leaves the token unresolved.
    fn token(&self, kind: &str, id: u32, prop: Option<&str>) -> Option<String>;

    /// `$bindpoint`, and what `$?b` asks for.
    fn bind_point(&self) -> Option<String> {
        None
    }

    /// `$?p`: 0 in a group, 1 in an instance group, 2 in none.
    fn group(&self) -> usize {
        2
    }
}

/// The token kinds in the order `FUN_1400b8010` tries them, and whether a kind reads a `.property`.
const KINDS: [(&str, bool); 13] = [
    ("item", false),
    ("schematic", false),
    ("vitem", false),
    ("creature", false),
    ("achievement", false),
    ("keybinding", false),
    ("eff", true),
    ("spell", true),
    ("cc", true),
    ("smod", true),
    ("emod", true),
    ("thrsh", true),
    ("gf", true),
];

/// How deep a text may nest; a deeper one is inserted as it is.
const MAX_DEPTH: usize = 7;

/// Formats `text` with `args`, reading tokens from `tokens`; without it they come out empty. The first argument starts
/// as the current one (`FUN_1400b7480`).
pub fn format(text: &str, args: &[Arg], tokens: Option<&dyn Tokens>) -> String {
    let current = (!args.is_empty()).then_some(0);
    Formatter { args, tokens, current, numeric: false, depth: 0, out: Out::default() }.nested(text)
}

/// [`format`] with positional texts.
pub fn format_texts(text: &str, args: &[String]) -> String {
    format(text, &args.iter().map(|a| Arg::either(a)).collect::<Vec<_>>(), None)
}

/// [`format`] with named texts.
pub fn format_named(text: &str, vars: &[(&str, String)]) -> String {
    format(text, &named_args(vars), None)
}

/// Named texts as arguments; an empty name leaves only the position.
pub(crate) fn named_args(vars: &[(&str, String)]) -> Vec<Arg> {
    let keys = |k: &str| if k.is_empty() { Vec::new() } else { vec![k.to_string()] };
    vars.iter().map(|(k, v)| Arg { keys: keys(k), ..Arg::either(v) }).collect()
}

/// The text being built, with the flags the next insertion takes.
#[derive(Default)]
struct Out {
    text: String,
    /// `$^` (upper, true) or `$~` (lower): the case of the next letter or digit.
    upper: Option<bool>,
    /// `$i`: the next insertion gets an indefinite article.
    article: bool,
}

impl Out {
    fn push(&mut self, c: char) {
        match self.upper.filter(|_| c.is_alphanumeric()) {
            Some(true) => self.text.extend(c.to_uppercase()),
            Some(false) => self.text.extend(c.to_lowercase()),
            None => return self.text.push(c),
        }
        self.upper = None;
    }

    /// Inserts a text without its `{...}` notes (`FUN_1400b8980`), after its article (`FUN_1400c2500`).
    fn insert(&mut self, s: &str) {
        let bare = strip_notes(s);
        if std::mem::take(&mut self.article) && !bare.is_empty() {
            let article = match note(s, "i") {
                Some(a) => a,
                None if bare.starts_with(|c: char| "aeiou".contains(c.to_ascii_lowercase())) => "an",
                None => "a",
            };
            article.chars().chain([' ']).for_each(|c| self.push(c));
        }
        bare.chars().for_each(|c| self.push(c));
    }

    /// Inserts a literal argument's text as it is (`FUN_1400b8980`'s path for an argument whose slot 1 says 0).
    fn insert_literal(&mut self, s: &str) {
        s.chars().for_each(|c| self.push(c));
    }
}

/// A name as the client shows it on its own, without its `{...}` notes: `"$1n"` of an argument with that name
/// (`FUN_1404ddaf0`), as `Item:GetName` gives it.
pub fn plain_name(name: &str) -> String {
    if name.contains(['{', '$', '\\']) { format("$1n", &[Arg::text(name)], None) } else { name.to_string() }
}

/// `s` without its `{...}` spans.
fn strip_notes(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some((before, after)) = rest.split_once('{') {
        out.push_str(before);
        rest = after.split_once('}').map_or("", |(_, r)| r);
    }
    out + rest
}

/// The text of `s`'s `{kind:text}` note.
fn note<'s>(s: &'s str, kind: &str) -> Option<&'s str> {
    let start = s.find(&format!("{{{kind}:"))? + kind.len() + 2;
    s[start..].split_once('}').map(|(n, _)| n)
}

/// A name for `count` of it (`FUN_1400c2830`): its `{p:...}` plural, else the regular one.
fn plural(name: &str, count: i32) -> String {
    if count == 1 || name.is_empty() {
        return name.to_string();
    }
    if let Some(p) = note(name, "p") {
        return p.to_string();
    }
    let bare = strip_notes(name);
    match bare.chars().last() {
        Some('s') => bare,
        Some('y') => format!("{}ies", &bare[..bare.len() - 1]),
        _ => bare + "s",
    }
}

struct Formatter<'a> {
    args: &'a [Arg],
    tokens: Option<&'a dyn Tokens>,
    /// The argument last named, which codes without one use.
    current: Option<usize>,
    /// `$1`...`$9` was read: one letter follows, with no `(name)`.
    numeric: bool,
    depth: usize,
    out: Out,
}

impl Formatter<'_> {
    /// `text` formatted on its own, with the same arguments.
    fn nested(&mut self, text: &str) -> String {
        if self.depth >= MAX_DEPTH {
            return text.to_string();
        }
        self.depth += 1;
        let outer = std::mem::take(&mut self.out);
        self.run(&text.chars().collect::<Vec<_>>());
        self.depth -= 1;
        std::mem::replace(&mut self.out, outer).text
    }

    fn run(&mut self, s: &[char]) {
        let mut i = 0;
        while i < s.len() {
            if s[i] == '\\' && s.get(i + 1) == Some(&'n') {
                self.out.push('\n');
                i += 2;
            } else if s[i] == '$' {
                i = self.variable(s, i + 1);
            } else {
                self.out.push(s[i]);
                i += 1;
            }
        }
    }

    /// Handles what follows a `$`, from `i`; returns where the text goes on.
    fn variable(&mut self, s: &[char], mut i: usize) -> usize {
        let start = i;
        self.numeric = false;
        while let Some(&c) = s.get(i) {
            if let Some((text, end)) = self.token(s, i) {
                let text = self.nested_notes(&text);
                self.out.insert(&text);
                return end;
            }
            match c {
                '$' if i == start => {
                    self.out.push('$');
                    return i + 1;
                }
                '$' => {}
                '^' => self.out.upper = Some(true),
                '~' => self.out.upper = Some(false),
                'i' => self.out.article = true,
                '1'..='9' => {
                    let n = c as usize - '1' as usize;
                    self.current = (n < self.args.len()).then_some(n);
                    self.numeric = true;
                }
                '(' => {
                    let (text, end) = self.parens(s, i);
                    if let Some(text) = text {
                        let text = self.nested_notes(&text);
                        self.out.insert(&text);
                    }
                    return if s.get(end) == Some(&']') { end + 1 } else { end };
                }
                '?' => return self.choice(s, i),
                _ => return (i + self.code(s, i).max(1)).min(s.len()),
            }
            i += 1;
        }
        i
    }

    /// A value formatted on its own; its `{...}` notes stay for the insertion to read.
    fn nested_notes(&mut self, text: &str) -> String {
        if text.contains(['$', '\\']) { self.nested(text) } else { text.to_string() }
    }

    /// The token at `i` and where it ends: at its `)` for the kinds with a property (`FUN_1400b8010`).
    fn token(&self, s: &[char], i: usize) -> Option<(String, usize)> {
        let tokens = self.tokens?;
        let starts = |p: &str| {
            let mut at = s.get(i..).unwrap_or(&[]).iter();
            p.chars().all(|c| at.next().is_some_and(|x| x.eq_ignore_ascii_case(&c)))
        };
        if starts("bindpoint") {
            return tokens.bind_point().map(|t| (t, i + "bindpoint".len()));
        }
        let (kind, takes_prop) = KINDS.into_iter().find(|(k, _)| starts(k) && s.get(i + k.len()) == Some(&'='))?;
        let from = i + kind.len() + 1;
        let digits = from + s[from..].iter().take_while(|c| c.is_ascii_digit()).count();
        let id = s[from..digits].iter().collect::<String>().parse().ok()?;
        if !takes_prop {
            return tokens.token(kind, id, None).map(|t| (t, digits));
        }
        let end = digits + s[digits..].iter().position(|&c| c == ')').unwrap_or(s.len() - digits);
        let prop: Option<String> = (s.get(digits) == Some(&'.')).then(|| s[digits + 1..end].iter().collect());
        tokens.token(kind, id, prop.as_deref()).map(|t| (t, end))
    }

    /// The text of the `(...)` at `i`, and where it ends (`FUN_1400b7780`): a token; an argument's name or, after a
    /// dot, its property; or a property of the current argument. It makes its argument the current one.
    fn parens(&mut self, s: &[char], i: usize) -> (Option<String>, usize) {
        let close = s[i..].iter().position(|&c| c == ')').map(|n| i + n);
        let end = close.map_or(s.len(), |c| c + 1);
        if let Some((text, _)) = self.token(s, i + 1) {
            return (Some(text), end);
        }
        let inner: String = s[i + 1..close.unwrap_or(i + 1)].iter().collect();
        if inner.is_empty() {
            return (None, end);
        }
        let text = match inner.split_once('.') {
            Some((name, prop)) => self.named(name).and_then(|a| {
                self.current = Some(a);
                self.args[a].prop(prop).map(str::to_string)
            }),
            None => match self.named(&inner) {
                Some(a) => {
                    self.current = Some(a);
                    self.args[a].name.clone()
                }
                None => self.current.and_then(|a| self.args[a].prop(&inner)).map(str::to_string),
            },
        };
        (text, end)
    }

    /// The argument called `name`, or at that position.
    fn named(&self, name: &str) -> Option<usize> {
        let keyed = self.args.iter().position(|a| a.keys.iter().any(|k| k.eq_ignore_ascii_case(name)));
        keyed.or_else(|| name.parse::<usize>().ok().and_then(|n| n.checked_sub(1)).filter(|&n| n < self.args.len()))
    }

    /// Writes what the code at `i` asks of its argument, and returns how much of the text it was; 0 when it is none
    /// (`FUN_1400c1980`).
    fn code(&mut self, s: &[char], i: usize) -> usize {
        let (letters, mut used, name) = if std::mem::take(&mut self.numeric) {
            let Some(a) = self.current else { return 0 };
            (1, 1, self.args[a].name.clone())
        } else {
            match s[i + 1..].iter().position(|&c| c == '(') {
                Some(n) => {
                    let open = i + 1 + n;
                    let (text, end) = self.parens(s, open);
                    (open - i, end - i, text)
                }
                None => {
                    let Some(a) = self.current else { return 0 };
                    (s.len() - i, s.len() - i, self.args[a].name.clone())
                }
            }
        };
        if s[i] == '[' {
            return 1;
        }
        if letters > 1 {
            self.numeric = true;
            return self.code(s, i);
        }
        let literal = self.current.is_some_and(|a| self.args[a].literal);
        let name = match name {
            Some(n) if literal => n,
            n => n.map(|n| self.nested_notes(&n)).unwrap_or_default(),
        };
        let arg = self.current.map(|a| &self.args[a]);
        let count = arg.map_or(0, |a| a.count);
        // The pronouns: male, female, neither, and for a count of 2 or more.
        let pronoun = |forms: [&'static str; 4]| {
            arg.map_or("", |a| if a.count < 2 { forms[a.sex.min(SEX_NONE)] } else { forms[3] }).to_string()
        };
        // "3 Wolves": the number, a no-break space and the name for that many.
        let counted = |n: String| if name.is_empty() { n } else { format!("{n}\u{a0}{}", plural(&name, count)) };
        let text = match s[i].to_ascii_lowercase() {
            'n' => name,
            'p' if name.is_empty() => name,
            'p' => {
                let bare = strip_notes(&name);
                let mark = if bare.ends_with('s') { "'" } else { "'s" };
                bare + mark
            }
            '#' => arg.map_or(String::new(), |_| plural(&name, count)),
            '+' => arg.map_or(String::new(), |_| counted(count.to_string())),
            'f' => match arg {
                Some(a) => {
                    let decimals = s.get(i + 1).and_then(|c| c.to_digit(10));
                    used += usize::from(decimals.is_some());
                    counted(grouped(a.float, decimals.unwrap_or(9) as usize))
                }
                None => String::new(),
            },
            'c' => arg.map_or(String::new(), |_| count.to_string()),
            'm' => plural(&name, 2),
            't' => arg.map_or(String::new(), |_| clock(count as u32)),
            'o' => pronoun(["him", "her", "it", "them"]),
            's' => pronoun(["he", "she", "it", "they"]),
            'r' => pronoun(["himself", "herself", "itself", "themselves"]),
            'h' => pronoun(["his", "hers", "its", "theirs"]),
            'a' => pronoun(["his", "her", "its", "their"]),
            _ => return 0,
        };
        if literal && matches!(s[i].to_ascii_lowercase(), 'n') {
            self.out.insert_literal(&text);
        } else {
            self.out.insert(&text);
        }
        used
    }

    /// `$?x/a/b/c;`: one of the parts, by condition `x` (`FUN_1400b86f0`). `i` is at the `?`.
    fn choice(&mut self, s: &[char], i: usize) -> usize {
        let Some(&condition) = s.get(i + 1) else { return s.len() };
        let mut at = i + 2;
        let condition = condition.to_ascii_lowercase();
        let mut named = None;
        if matches!(condition, 'e' | 'g') && s.get(at) == Some(&'(') {
            (named, at) = self.parens(s, at);
        }
        let arg = self.current.map(|a| &self.args[a]);
        let index = match condition {
            'b' => usize::from(self.tokens.and_then(|t| t.bind_point()).is_none()),
            'e' => usize::from(named.is_none()),
            'f' => arg.map_or(0, |a| match a.faction {
                166 => 0,
                167 => 1,
                _ => 2,
            }),
            'g' => arg.map_or(0, |a| a.sex),
            'p' => self.tokens.map_or(2, |t| t.group()),
            'q' => usize::from(arg.is_some_and(|a| a.count != 0)),
            // PROVISIONAL: what `c` asks is not identified; its flag is taken as clear.
            _ => 1,
        };
        let end = at + s[at..].iter().position(|&c| c == ';').unwrap_or(s.len() - at);
        let body: String = s[at..end].iter().collect();
        let parts: Vec<&str> = body.split('/').filter(|p| !p.is_empty()).collect();
        if let Some(part) = parts.get(index).or(parts.last()) {
            let text = self.nested(part);
            self.out.insert(&text);
        }
        (end + 1).min(s.len())
    }
}

/// `v` with `decimals` decimals and commas between thousands (`FUN_14034c610`, which formats by the locale).
fn grouped(v: f32, decimals: usize) -> String {
    let s = format!("{:.*}", decimals, v.abs());
    let (int, frac) = s.split_once('.').map_or((s.as_str(), None), |(i, f)| (i, Some(f)));
    let mut out = String::new();
    if v < 0.0 {
        out.push('-');
    }
    for (i, c) in int.chars().enumerate() {
        if i != 0 && (int.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if let Some(f) = frac {
        out.push('.');
        out.push_str(f);
    }
    out
}

/// Milliseconds as `mm:ss`, `hh:mm:ss` or `Nd hh:mm:ss`.
fn clock(ms: u32) -> String {
    let s = ms / 1000;
    let (d, h, m, s) = (s / 86_400, s / 3600 % 24, s / 60 % 60, s % 60);
    match (d, h) {
        (0, 0) => format!("{m:02}:{s:02}"),
        (0, _) => format!("{h:02}:{m:02}:{s:02}"),
        _ => format!("{d}d {h:02}:{m:02}:{s:02}"),
    }
}

/// `String_GetWeaselString`'s arguments (`FUN_140040ea0`, in game `FUN_14050da00`): numbers count, texts name, a table
/// (`FUN_1400407f0`, `FUN_14050d3a0`) gives `name`, `count`, `sex` ("male" / "female"), `key` and any other property,
/// and an object gives its `GetName`. Nil and booleans take no position. **PROVISIONAL**: an object's other
/// properties (a unit's level, race, title) and a table's properties given as text ids are left out.
pub fn lua_args(lua: &Lua, values: &[Value]) -> mlua::Result<Vec<Arg>> {
    let mut args = Vec::new();
    for v in values {
        args.push(match v {
            Value::Integer(n) => Arg::number(*n as f64),
            Value::Number(n) => Arg::number(*n),
            Value::String(s) => Arg::text(s.to_string_lossy()),
            // FUN_14050d3a0 reads `strLiteral` first; a table with one is a literal and nothing else of it counts.
            Value::Table(t) if t.contains_key("strLiteral")? => {
                let text = lua.coerce_string(t.get::<Value>("strLiteral")?)?.map(|s| s.to_string_lossy());
                Arg { name: text, literal: true, ..Arg::default() }
            }
            Value::Table(t) => {
                let mut a = Arg::default();
                for pair in t.pairs::<Value, Value>() {
                    let (Value::String(k), v) = pair? else { continue };
                    let k = k.to_string_lossy();
                    let text = lua.coerce_string(v.clone())?.map(|s| s.to_string_lossy());
                    match k.to_ascii_lowercase().as_str() {
                        "sex" => match text.unwrap_or_default().to_ascii_lowercase().as_str() {
                            "male" => a.sex = 0,
                            "female" => a.sex = 1,
                            _ => {}
                        },
                        "name" => a.name = text,
                        "key" => a.keys = text.into_iter().collect(),
                        "count" => {
                            let n = lua.coerce_number(v)?.unwrap_or(0.0);
                            (a.count, a.float) = (n as i32, n as f32);
                        }
                        _ => {
                            if let (Value::String(_), Some(text)) = (v, text) {
                                a.props.push((k, text));
                            }
                        }
                    }
                }
                a
            }
            Value::UserData(u) => match u.get::<Value>("GetName") {
                Ok(Value::Function(f)) => Arg { name: f.call::<Option<String>>(u.clone())?, ..Arg::default() },
                _ => continue,
            },
            _ => continue,
        });
    }
    Ok(args)
}

/// `v` to at most three decimals (`FUN_1404de6f0`).
pub fn float_text(v: f32) -> String {
    trimmed(v, 3)
}

/// Seconds to at most two decimals (`FUN_1404de760`).
pub fn seconds_text(v: f32) -> String {
    trimmed(v, 2)
}

/// `v` to at most `decimals` decimals, without the zeros at the end.
fn trimmed(v: f32, mut decimals: usize) -> String {
    let v = if v < 0.0 { v - 0.00005 } else { v + 0.00005 };
    let mut kept = (v * 10f32.powi(decimals as i32)) as i32;
    while decimals > 0 && kept % 10 == 0 {
        kept /= 10;
        decimals -= 1;
    }
    format!("{v:.decimals$}")
}

/// Permille as a percentage (`FUN_1404de7d0`).
pub fn percent_text(permille: i32) -> String {
    let decimals = usize::from(permille % 10 != 0);
    format!("{:.decimals$}%", permille as f32 * 0.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counted(name: &str, count: i32) -> Arg {
        Arg { count, float: count as f32, ..Arg::text(name) }
    }

    #[test]
    fn positional_arguments() {
        let t = |s: &str, a: &[&str]| format_texts(s, &a.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(t("#$1c in $2n", &["3", "Thayd"]), "#3 in Thayd");
        assert_eq!(t("$1 and $3n", &["x"]), "and ");
        assert_eq!(t("cost $5", &[]), "cost ");
        assert_eq!(t("a$$b \\n c", &[]), "a$b \n c");
        assert_eq!(t("$^$1n, $~$2n", &["abc", "DEF"]), "Abc, dEF");
        assert_eq!(format("$1n|$1c|$1f2", &[Arg::number(1234.5)], None), "|1234|1,234.50");
    }

    #[test]
    fn named_arguments() {
        let v = |k: &'static str, s: &str| [(k, s.to_string())];
        assert_eq!(format_named("+$c(XP) Path XP", &v("xp", "5")), "+5 Path XP");
        assert_eq!(format_named("$n(unit) and $p(unit)", &v("unit", "Tess")), "Tess and Tess'");
        assert_eq!(format_named("$p(owner) Scanbot", &[]), " Scanbot");
        assert_eq!(format_named("$(unit)!", &v("unit", "Tess")), "Tess!");
    }

    #[test]
    fn counts_and_plurals() {
        assert_eq!(format("$1+", &[counted("Focus", 35)], None), "35\u{a0}Focus");
        assert_eq!(format("$1+", &[counted("Wolf{p:Wolves}", 2)], None), "2\u{a0}Wolves");
        assert_eq!(format("$1+", &[counted("Wolf{p:Wolves}", 1)], None), "1\u{a0}Wolf");
        assert_eq!(format("$1# $1m", &[counted("Penny", 1)], None), "Penny Pennies");
        assert_eq!(format("$i$1n, $i$2n", &[Arg::text("apple"), Arg::text("bear")], None), "an apple, a bear");
        assert_eq!(format("$1t", &[Arg::number(3_723_000.0)], None), "01:02:03");
    }

    #[test]
    fn literals_go_in_as_they_are() {
        // CombatLog.lua builds its line templates this way, then formats them with the real names.
        let lit = |s: &str| Arg { literal: true, ..Arg::text(s) };
        let template =
            format("$1n uses $2n on $3n", &[lit("$1n"), lit("<T Font=\"x\">$2n</T>"), lit("$3n{i:the}")], None);
        assert_eq!(template, "$1n uses <T Font=\"x\">$2n</T> on $3n{i:the}");
        assert_eq!(format("$1n uses $2n", &[Arg::text("Tess"), Arg::text("Zap")], None), "Tess uses Zap");
    }

    #[test]
    fn a_name_on_its_own_loses_its_notes() {
        assert_eq!(plain_name("Outrider's Hand Warmers{p:Outrider's Hand Warmers}"), "Outrider's Hand Warmers");
        assert_eq!(plain_name("Commander Durek"), "Commander Durek");
    }

    #[test]
    fn an_argument_has_several_keys_and_the_first_starts_as_the_current() {
        let props = vec![("class".to_string(), "Esper".to_string())];
        let player = Arg { keys: vec!["target".into(), "player".into()], props, ..Arg::text("Tess") };
        let args = [Arg { keys: vec!["self".into()], ..Arg::text("Durek") }, player];
        let t = |s| format(s, &args, None);
        assert_eq!(t("$(player.name) is $i(player.class), $n(target)"), "Tess is an Esper, Tess");
        assert_eq!(t("$(self.visual=131)Hello, $2n."), "Hello, Tess.");
        assert_eq!(t("$(name) and $(PLAYER.name)"), "Durek and Tess");
    }

    #[test]
    fn choices() {
        let exile = Arg { faction: 167, sex: 1, ..Arg::text("Tess") };
        assert_eq!(format("$1n$?f/Dominion/Exile/None;.", std::slice::from_ref(&exile), None), "TessExile.");
        assert_eq!(format("$?g(1)/he/she;", &[exile], None), "she");
        assert_eq!(format("$?e(x)/has $n(x)/none;", &[], None), "none");
    }

    struct Fake;
    impl Tokens for Fake {
        fn token(&self, kind: &str, id: u32, prop: Option<&str>) -> Option<String> {
            (id == 7).then(|| format!("{kind}:{}", prop.unwrap_or("wolf{p:wolves}")))
        }
    }

    #[test]
    fn tokens() {
        let t = |s| format(s, &[], Some(&Fake));
        assert_eq!(t("a $(eff=7.input0pct) b"), "a eff:input0pct b");
        assert_eq!(t("$[$(EFF=7.x)]s"), "eff:xs");
        assert_eq!(t("[$(eff=8.x)"), "[");
        assert_eq!(t("$n(creature=7), $m(creature=7), $creature=7."), "creature:wolf, wolves, creature:wolf.");
    }

    #[test]
    fn numbers() {
        assert_eq!([float_text(5.0), float_text(1.25), float_text(0.0004)], ["5", "1.25", "0"]);
        assert_eq!([seconds_text(1.5), seconds_text(0.25), seconds_text(10.0)], ["1.5", "0.25", "10"]);
        assert_eq!([percent_text(250), percent_text(125)], ["25%", "12.5%"]);
    }
}
